use super::state::{DaemonState, SharedState, lock};
use crate::analyzer::{DvMode, HdrType};
use crate::config::{AppConfig, Encoder, VideoCodec};
use crate::disc::worker::DiscEvent;
use crate::i18n::{Msg, t};
use crate::queue::job::{apply_to_remaining, apply_track_config};
use crate::queue::{
    EncodingJob, JobStatus, SourceIdentity, collect_video_files, is_video_file,
    make_output_paths_unique,
};
use crate::utils::non_blank;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::time::Duration;

/// Full daemon state for an attached client, its tag (a hash of the body that
/// changes whenever the body does) and the milliseconds since daemon start at
/// which the state was read.
pub fn snapshot(shared: &SharedState) -> (Value, String, u64) {
    use std::hash::{Hash, Hasher};

    let state = lock(shared);
    let queue = &state.queue.state;
    let progress: Vec<Value> = queue
        .jobs
        .iter()
        .zip(state.queue.ids())
        .filter_map(|(job, id)| match job.status {
            JobStatus::Encoding { progress }
            | JobStatus::Searching { progress }
            | JobStatus::Ripping { progress } => Some(json!({"id": id, "progress": progress})),
            _ => None,
        })
        .collect();
    let disc = &state.disc;
    let body = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "instance": state.instance,
        "queue": state.queue.as_persistable(),
        "progress": progress,
        "elapsed_secs": queue.elapsed_time().map(|d| d.as_secs()),
        "eta_secs": queue.estimated_time_remaining().map(|d| d.as_secs()),
        "live_codec": state.live_codec(),
        "codec_support": state.deps.codecs,
        "encoding_active": state.encoding_active,
        "recursive_scan_active": state.recursive_scan_active,
        "unreadable_queue": state
            .unreadable_queue
            .as_ref()
            .map(|p| p.display().to_string()),
        "disc": {
            "drives": disc.drives,
            "scanned_source": disc.scanned_source,
            "disc_type": disc.disc_type,
            "titles": disc.titles,
            "active": disc.active,
            "scanning": disc.scanning,
            "listing": disc.listing,
            "error": disc.error,
        },
    });
    let taken_ms = u64::try_from(state.started_at.elapsed().as_millis()).unwrap_or(u64::MAX);
    drop(state);

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_vec(&body)
        .unwrap_or_default()
        .hash(&mut hasher);
    let tag = format!("{:016x}", hasher.finish());
    (body, tag, taken_ms)
}

/// Waits until the tag differs from `since` or `max_wait` passes, re-checking
/// every `every`. Returns the final body with `tag` and `taken_ms` inserted.
pub fn snapshot_wait(
    shared: &SharedState,
    since: Option<&str>,
    every: Duration,
    max_wait: Duration,
) -> Value {
    let deadline = std::time::Instant::now() + max_wait;
    #[cfg(test)]
    let mut waited = false;
    loop {
        let (mut body, tag, taken_ms) = snapshot(shared);
        if since != Some(tag.as_str()) || std::time::Instant::now() >= deadline {
            #[cfg(test)]
            if waited {
                lock(shared).waiting_snapshots -= 1;
            }
            body["tag"] = json!(tag);
            body["taken_ms"] = json!(taken_ms);
            return body;
        }
        #[cfg(test)]
        if !waited {
            lock(shared).waiting_snapshots += 1;
            waited = true;
        }
        std::thread::sleep(every);
    }
}

/// Whether a job's tracks can still be changed. False once its encode is under
/// way, with the selection already in the running `FFmpeg` command.
fn tracks_editable(state: &super::state::DaemonState, id: u64, job: &EncodingJob) -> bool {
    !state.in_active_session(id)
        && matches!(job.status, JobStatus::Ready | JobStatus::AwaitingConfig)
}

const DV_KEEP: &str = "keep";
const DV_HDR10: &str = "hdr10";

pub(crate) fn dv_mode_name(mode: DvMode) -> &'static str {
    match mode {
        DvMode::KeepDolbyVision => DV_KEEP,
        DvMode::ToHdr10 => DV_HDR10,
    }
}

/// Read a JSON array of track indices. An absent key yields `current`; a
/// value that is not an array, or an unknown index, is an error.
fn valid_indices(
    body: &Value,
    key: &str,
    known: &[usize],
    current: &[usize],
) -> Result<Vec<usize>, String> {
    let Some(value) = body.get(key) else {
        return Ok(current.to_vec());
    };
    let Some(array) = value.as_array() else {
        return Err(format!("{key} must be an array"));
    };
    let mut out = Vec::with_capacity(array.len());
    for value in array {
        let Some(raw) = value.as_u64() else {
            return Err(format!("{key} must contain non-negative integers"));
        };
        let Ok(index) = usize::try_from(raw) else {
            return Err(format!("{key} contains an out-of-range index"));
        };
        if !known.contains(&index) {
            return Err(format!("{key} contains unknown track index {index}"));
        }
        out.push(index);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// Read an optional JSON boolean. `None` when the key is absent; an error
/// when it holds anything but a boolean.
fn optional_bool(body: &Value, key: &str) -> Result<Option<bool>, String> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(format!("{key} must be true or false")),
    }
}

/// Refuses track choices made for another codec than the one in use, or
/// options an experimental codec does not take. `target` is the codec the
/// client showed; one that does not send it only knows AV1.
fn target_refusal(
    state: &super::state::DaemonState,
    job: &EncodingJob,
    target: Option<VideoCodec>,
    apply_remaining: bool,
    remux_only: Option<bool>,
) -> Option<(u16, Value)> {
    let live = state.live_codec();
    if target.is_some_and(VideoCodec::is_experimental)
        && (apply_remaining || remux_only == Some(true))
    {
        return Some((
            400,
            json!({"error": "an experimental codec takes one job at a time and no remux"}),
        ));
    }
    let bound = job.target.is_none_or(|bound| bound == live);
    let shown = match target {
        Some(shown) => shown == live,
        None => live == VideoCodec::Av1 && job.target == Some(VideoCodec::Av1),
    };
    let error = if !bound || !shown {
        Msg::ErrTargetChanged
    } else if job
        .metadata
        .as_ref()
        .is_some_and(|source| !live.accepts_source(source, job.temporary, false))
    {
        live.source_error()
    } else {
        let container = state.config.output.for_codec(live).container;
        return state
            .output_refusal(live, &container)
            .map(|error| (409, json!({"error": error})));
    };
    Some((409, json!({"error": t(state.config.language, error)})))
}

/// Why the codec in the settings cannot become `next`: experimental codecs
/// take no disc titles, and one is being ripped or waits to be encoded.
fn codec_conflict(state: &DaemonState, next: VideoCodec) -> Option<&'static str> {
    let unfinished_rip = || {
        let mut jobs = state.queue.state.jobs.iter();
        jobs.any(|job| job.temporary && !job.status.is_terminal())
    };
    (next.is_experimental()
        && next != state.live_codec()
        && (state.disc.active || unfinished_rip()))
    .then(|| t(state.config.language, Msg::ErrExperimentalDisc))
}

/// Replace one job's track selection and per-job options, and bind it to the
/// codec in use.
#[allow(clippy::too_many_lines)]
pub fn job_tracks_set(shared: &SharedState, body: &Value) -> (u16, Value) {
    let Some(id) = body.get("id").and_then(Value::as_u64) else {
        return (400, json!({"error": "missing 'id'"}));
    };

    let apply_remaining = match optional_bool(body, "apply_to_remaining") {
        Ok(value) => value.unwrap_or(false),
        Err(error) => return (400, json!({"error": error})),
    };

    let target: Option<VideoCodec> = match body.get("target").cloned().map(serde_json::from_value) {
        None => None,
        Some(Ok(target)) => target,
        Some(Err(_)) => {
            return (
                400,
                json!({"error": "target must be 'av1', 'vvc' or 'av2'"}),
            );
        }
    };

    let mut state = lock(shared);
    let encoder = state.config.encoder;
    let live = state.live_codec();
    let output_config = state.config.output.clone();

    let (selection, remux_only, dv_mode, audio_modes, subtitle_selected) = {
        let Some(job) = state.queue.job_by_id(id) else {
            return (404, json!({"error": "unknown job id"}));
        };
        if !tracks_editable(&state, id, job) {
            return (
                409,
                json!({"error": t(state.config.language, Msg::ErrJobNotEditable)}),
            );
        }

        let requested_remux = match optional_bool(body, "remux_only") {
            Ok(value) => value,
            Err(error) => return (400, json!({"error": error})),
        };
        if let Some(refusal) = target_refusal(&state, job, target, apply_remaining, requested_remux)
        {
            return refusal;
        }

        let audio_known: Vec<usize> = job.audio_tracks.iter().map(|t| t.index).collect();
        let subtitle_known: Vec<usize> = job.subtitle_tracks.iter().map(|t| t.index).collect();

        let current = &job.track_selection;
        let audio_indices =
            match valid_indices(body, "audio_indices", &audio_known, &current.audio_indices) {
                Ok(indices) => indices,
                Err(error) => return (400, json!({"error": error})),
            };
        // Kept a subset of the selection: the plan indexes per-stream codec
        // options by output position.
        let audio_to_opus =
            match valid_indices(body, "audio_to_opus", &audio_known, &current.audio_to_opus) {
                Ok(indices) => indices
                    .into_iter()
                    .filter(|i| audio_indices.contains(i))
                    .collect(),
                Err(error) => return (400, json!({"error": error})),
            };

        let subtitle_indices = match valid_indices(
            body,
            "subtitle_indices",
            &subtitle_known,
            &current.subtitle_indices,
        ) {
            Ok(indices) => indices,
            Err(error) => return (400, json!({"error": error})),
        };

        let selection = crate::tracks::TrackSelection {
            audio_indices,
            subtitle_indices,
            audio_to_opus,
        };

        // Both options are absent-means-unchanged; a client that only knows
        // about tracks leaves them as they stand.
        let remux_only = requested_remux.unwrap_or(job.remux_only);

        let dv_mode = match body.get("dv_mode") {
            None | Some(Value::Null) => job.dv_mode,
            Some(requested) => {
                let is_dv = job
                    .metadata
                    .as_ref()
                    .is_some_and(|meta| meta.hdr_type == HdrType::DolbyVision);
                if !is_dv {
                    return (400, json!({"error": "job is not a Dolby Vision source"}));
                }
                match requested.as_str() {
                    Some(DV_HDR10) => Some(DvMode::ToHdr10),
                    // Only SVT-AV1 can write the RPU.
                    Some(DV_KEEP) if encoder == Encoder::SvtAv1 => Some(DvMode::KeepDolbyVision),
                    // A stale keep under a hardware encoder cannot retain the
                    // RPU; rewrite to HDR10.
                    Some(DV_KEEP) if job.dv_mode == Some(DvMode::KeepDolbyVision) => {
                        Some(DvMode::ToHdr10)
                    }
                    Some(DV_KEEP) => {
                        return (
                            400,
                            json!({"error": format!(
                                "{} cannot write the Dolby Vision RPU",
                                encoder.display_name()
                            )}),
                        );
                    }
                    _ => return (400, json!({"error": "dv_mode must be 'keep' or 'hdr10'"})),
                }
            }
        };

        let audio_modes: Vec<Option<bool>> = job
            .audio_tracks
            .iter()
            .map(|track| {
                selection
                    .audio_indices
                    .contains(&track.index)
                    .then(|| selection.audio_to_opus.contains(&track.index))
            })
            .collect();
        let subtitle_selected: Vec<bool> = job
            .subtitle_tracks
            .iter()
            .map(|track| selection.subtitle_indices.contains(&track.index))
            .collect();

        (
            selection,
            remux_only,
            dv_mode,
            audio_modes,
            subtitle_selected,
        )
    };

    let job = state.queue.job_by_id_mut(id).expect("job checked above");
    let source_dv_profile = job.metadata.as_ref().and_then(|meta| meta.dv_profile);
    apply_track_config(
        job,
        selection,
        remux_only,
        dv_mode,
        &output_config,
        encoder,
        live,
    );

    let mut applied = json!({
        "audio_indices": job.track_selection.audio_indices,
        "audio_to_opus": job.track_selection.audio_to_opus,
        "subtitle_indices": job.track_selection.subtitle_indices,
        "remux_only": job.remux_only,
        "dv_mode": job.dv_mode.map(dv_mode_name),
    });

    let mut applied_count = 1;
    if apply_remaining {
        applied_count += apply_to_remaining(
            &mut state.queue.state.jobs,
            &audio_modes,
            &subtitle_selected,
            dv_mode,
            source_dv_profile,
            &output_config,
            encoder,
            target.is_some(),
        );
    }
    make_output_paths_unique(&mut state.queue.state.jobs);
    applied["applied"] = json!(applied_count);
    (200, applied)
}

/// Whether `path` sits inside `root`, comparing resolved paths: `..` segments
/// and symlinks do not step outside. An empty root allows everything.
pub fn within_root(path: &Path, root: &str) -> bool {
    confined_path(path, root).is_some()
}

/// The path to store: the spelling the user chose when unrestricted, and the
/// resolved path that was checked when under a browse root.
pub(crate) fn confined_path(path: &Path, root: &str) -> Option<PathBuf> {
    if root.is_empty() {
        return Some(path.to_path_buf());
    }
    let (Ok(path), Ok(root)) = (path.canonicalize(), PathBuf::from(root).canonicalize()) else {
        return None;
    };
    path.starts_with(root).then_some(path)
}

/// `path` resolved through its deepest existing ancestor, with the missing
/// components appended as written. `None` when a missing component is not a
/// plain name, or when no ancestor exists.
pub(crate) fn resolve_through_existing(path: &Path) -> Option<PathBuf> {
    for ancestor in path.ancestors() {
        if let Ok(resolved) = ancestor.canonicalize() {
            let rest = path.strip_prefix(ancestor).ok()?;
            return rest
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_)))
                .then(|| resolved.join(rest));
        }
    }
    None
}

/// Expand an add request into concrete video files and queue them.
#[allow(clippy::too_many_lines)]
pub fn queue_add(
    shared: &SharedState,
    probe_tx: &Sender<(u64, String)>,
    body: &Value,
    shutdown: &AtomicBool,
) -> (u16, Value) {
    if shutdown.load(std::sync::atomic::Ordering::SeqCst) {
        return (503, json!({"error": "daemon is shutting down"}));
    }
    let Some(path) = body.get("path").and_then(Value::as_str) else {
        return (400, json!({"error": "missing 'path'"}));
    };
    let mode = body.get("mode").and_then(Value::as_str).unwrap_or("file");
    let dry_run = match optional_bool(body, "dry_run") {
        Ok(value) => value.unwrap_or(false),
        Err(error) => return (400, json!({"error": error})),
    };
    let (browse_root, lang) = {
        let state = lock(shared);
        (
            state.config.daemon.browse_root.clone(),
            state.config.language,
        )
    };
    let _scan_guard = if mode == "folder_recursive" {
        match RecursiveScanGuard::acquire(shared) {
            Some(guard) => Some(guard),
            None => {
                return (409, json!({"error": t(lang, Msg::ErrScanRunning)}));
            }
        }
    } else {
        None
    };
    let path = PathBuf::from(path);
    // Confinement answers first; the existence check runs only on paths
    // already inside the browse root.
    let Some(path) = confined_path(&path, &browse_root) else {
        return (403, json!({"error": t(lang, Msg::ErrOutsideBrowseRoot)}));
    };
    if !path.exists() {
        return (400, json!({"error": t(lang, Msg::ErrPathMissing)}));
    }

    let mut files: Vec<PathBuf> = Vec::new();
    match mode {
        // A single file is queued whatever its name. The folder modes queue
        // every video file they find, including earlier outputs.
        "file" => {
            if !path.is_file() || !is_video_file(&path) {
                return (400, json!({"error": t(lang, Msg::ErrNotVideoFile)}));
            }
            files.push(path);
        }
        "folder" => {
            if !path.is_dir() {
                return (400, json!({"error": t(lang, Msg::ErrNotDirectory)}));
            }
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    files.extend(
                        entries
                            .filter_map(Result::ok)
                            .map(|e| e.path())
                            .filter(|p| p.is_file() && is_video_file(p)),
                    );
                }
                Err(e) => {
                    return (
                        400,
                        json!({"error": t(lang, Msg::ErrReadDirectory)
                            .replace("{error}", &e.to_string())}),
                    );
                }
            }
        }
        "folder_recursive" => {
            if !path.is_dir() {
                return (400, json!({"error": t(lang, Msg::ErrNotDirectory)}));
            }
            let root = (!browse_root.is_empty()).then(|| Path::new(&browse_root));
            let _ = collect_video_files(&path, root, &mut files, shutdown);
            if shutdown.load(std::sync::atomic::Ordering::SeqCst) {
                return (503, json!({"error": "daemon is shutting down"}));
            }
        }
        other => return (400, json!({"error": format!("unknown mode '{other}'")})),
    }

    // Scanning follows symlinks; a link can lead back out of the browse root
    // even from a folder inside it. Each result is re-checked.
    files = files
        .into_iter()
        .filter_map(|path| confined_path(&path, &browse_root))
        .collect();

    if files.is_empty() {
        return (400, json!({"error": t(lang, Msg::NoVideoFiles)}));
    }
    files.sort();

    if dry_run {
        let files: Vec<String> = files
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        return (200, json!({"files": files}));
    }

    let (added, already_queued, skipped) = super::add_paths(shared, probe_tx, files, &browse_root);
    (
        200,
        json!({
            "added": added,
            "already_queued": already_queued,
            "skipped": skipped,
        }),
    )
}

/// Keep at most one recursive scan in flight.
struct RecursiveScanGuard(SharedState);

impl RecursiveScanGuard {
    fn acquire(shared: &SharedState) -> Option<Self> {
        let mut state = lock(shared);
        if state.recursive_scan_active {
            return None;
        }
        state.recursive_scan_active = true;
        Some(Self(shared.clone()))
    }
}

impl Drop for RecursiveScanGuard {
    fn drop(&mut self) {
        lock(&self.0).recursive_scan_active = false;
    }
}

/// Remove a job unless its encode has already started.
pub fn queue_remove(shared: &SharedState, body: &Value) -> (u16, Value) {
    let Some(id) = body.get("id").and_then(Value::as_u64) else {
        return (400, json!({"error": "missing 'id'"}));
    };
    let mut state = lock(shared);
    let Some(job) = state.queue.job_by_id(id) else {
        return (404, json!({"error": "unknown job id"}));
    };
    if state.in_active_session(id) {
        return (
            409,
            json!({"error": t(state.config.language, Msg::ErrJobEncoding)}),
        );
    }
    // A `Ripping` job is owned by the disc worker and stays while the
    // extraction runs.
    if matches!(job.status, JobStatus::Ripping { .. }) {
        return (
            409,
            json!({"error": t(state.config.language, Msg::ErrJobRipping)}),
        );
    }
    let was_ready = matches!(job.status, JobStatus::Ready);
    let staged = job.temporary.then(|| job.path.clone());
    state.queue.remove(id);
    if was_ready {
        let remaining_ready = state.queue.state.ready_count();
        state.queue.state.total_jobs_to_encode = state.queue.state.encoding_progress_done
            + usize::from(state.encoding_active)
            + remaining_ready;
    }
    let root = crate::disc::staging::staging_root(&state.config);
    drop(state);
    // Deletion runs with the lock released.
    if let Some(path) = staged {
        crate::disc::staging::discard_staged(&root, &path);
    }
    (200, json!({"ok": true}))
}

/// Raise a ready job by one queue position.
pub fn queue_move_up(shared: &SharedState, body: &Value) -> (u16, Value) {
    let Some(id) = body.get("id").and_then(Value::as_u64) else {
        return (400, json!({"error": "missing 'id'"}));
    };
    let mut state = lock(shared);
    if state.queue.job_by_id(id).is_none() {
        return (404, json!({"error": "unknown job id"}));
    }
    if state.in_active_session(id) {
        return (
            409,
            json!({"error": t(state.config.language, Msg::ErrJobEncoding)}),
        );
    }
    let moved = state.queue.move_ready_up(id);
    (200, json!({"moved": moved}))
}

/// A failed or cancelled job whose source can be read again.
struct RetrySource {
    /// The job's path when it was checked.
    listed: PathBuf,
    /// The path to encode from.
    path: PathBuf,
    canonical: PathBuf,
    identity: SourceIdentity,
}

/// Check the source of a job to retry, touching the filesystem: it must be a
/// file inside `root`, or inside `staging` for a ripped title.
fn retry_source(listed: PathBuf, ripped: bool, root: &str, staging: &Path) -> Option<RetrySource> {
    let path = if ripped {
        confined_path(&listed, &staging.to_string_lossy())?;
        // The staging folder is recognised by this spelling when deleted.
        listed.clone()
    } else {
        confined_path(&listed, root)?
    };
    path.to_str()?;
    if !path.is_file() {
        return None;
    }
    Some(RetrySource {
        canonical: path.canonicalize().ok()?,
        identity: SourceIdentity::from_path(&path).ok()?,
        listed,
        path,
    })
}

/// Queue failed and cancelled jobs again. A job whose source is unchanged
/// keeps its track choices; any other is analysed again. Jobs that cannot run
/// again are left as they are and counted as refused.
pub fn queue_retry(
    shared: &SharedState,
    probe_tx: &Sender<(u64, String)>,
    body: &Value,
) -> (u16, Value) {
    let ids: Option<Vec<u64>> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|ids| ids.iter().map(Value::as_u64).collect());
    let Some(mut ids) = ids else {
        return (400, json!({"error": "'ids' must be a list of job ids"}));
    };
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(*id));
    let shutting_down = (503, json!({"error": "daemon is shutting down"}));

    let (accepted, to_analyze) = loop {
        let (config, jobs, queued) = {
            let state = lock(shared);
            let jobs: Vec<(u64, PathBuf, bool)> = ids
                .iter()
                .filter_map(|&id| Some((id, state.queue.job_by_id(id)?)))
                .filter(|(_, job)| job.can_retry())
                .map(|(id, job)| (id, job.path.clone(), job.temporary))
                .collect();
            (state.config.clone(), jobs, unfinished_paths(&state))
        };
        let root = &config.daemon.browse_root;
        let staging = crate::disc::staging::staging_root(&config);
        let homeless = crate::disc::staging::require_destination(&config).is_err();
        // Files are checked with the lock released.
        let mut sources: HashMap<u64, RetrySource> = jobs
            .into_iter()
            .filter_map(|(id, path, ripped)| {
                Some((id, retry_source(path, ripped, root, &staging)?))
            })
            .collect();
        let mut busy_paths: HashSet<PathBuf> = queued
            .iter()
            .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
            .collect();
        let mut busy_files: HashSet<SourceIdentity> = queued
            .iter()
            .filter_map(|path| SourceIdentity::from_path(path).ok())
            .collect();

        let mut state = lock(shared);
        if state
            .shutting_down
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return shutting_down;
        }
        // Check again when a file was queued or a folder setting changed
        // meanwhile.
        if state.config.daemon.browse_root != *root
            || state.config.output != config.output
            || crate::disc::staging::staging_root(&state.config) != staging
            || unfinished_paths(&state)
                .iter()
                .any(|path| !queued.contains(path))
        {
            continue;
        }

        let accepted: Vec<(usize, RetrySource)> = ids
            .iter()
            .filter_map(|id| {
                let source = sources.remove(id)?;
                let index = state.queue.index_of(*id)?;
                let job = &state.queue.state.jobs[index];
                if !job.can_retry() || job.path != source.listed || (job.temporary && homeless) {
                    return None;
                }
                let new_path = busy_paths.insert(source.canonical.clone());
                let new_file = busy_files.insert(source.identity.clone());
                (new_path && new_file).then_some((index, source))
            })
            .collect();
        if !accepted.is_empty() {
            state.queue.state.reset_session_if_finished();
        }
        let output = state.config.output.clone();
        let encoder = state.config.encoder;
        let live = state.live_codec();
        let retried = accepted.len();
        let mut to_analyze = Vec::new();
        for (index, source) in accepted {
            let id = state.queue.ids()[index];
            state.queue.state.uncount(index);
            let job = &mut state.queue.state.jobs[index];
            job.path = source.path;
            if job.prepare_retry(&source.identity, &output, encoder, live) {
                to_analyze.push((id, job.path.to_string_lossy().into_owned()));
            }
        }
        if retried > 0 {
            make_output_paths_unique(&mut state.queue.state.jobs);
        }
        break (retried, to_analyze);
    };

    let retried = accepted - super::send_to_prober(shared, probe_tx, to_analyze);
    (
        200,
        json!({"retried": retried, "refused": ids.len() - retried}),
    )
}

/// Sources of every job that has not ended.
fn unfinished_paths(state: &super::state::DaemonState) -> Vec<PathBuf> {
    let jobs = state.queue.state.jobs.iter();
    jobs.filter(|job| !job.status.is_terminal())
        .map(|job| job.path.clone())
        .collect()
}

/// Stop encoding one job. The next ready job then starts.
pub fn queue_skip(shared: &SharedState, body: &Value) -> (u16, Value) {
    let Some(id) = body.get("id").and_then(Value::as_u64) else {
        return (400, json!({"error": "missing 'id'"}));
    };
    let state = lock(shared);
    if state.queue.job_by_id(id).is_none() {
        return (404, json!({"error": "unknown job id"}));
    }
    let Some(session) = state
        .session
        .as_ref()
        .filter(|_| state.in_active_session(id))
    else {
        return (
            409,
            json!({"error": t(state.config.language, Msg::ErrJobNotEncoding)}),
        );
    };
    session
        .cancel_flag
        .store(true, std::sync::atomic::Ordering::Release);
    (200, json!({"ok": true}))
}

/// Cancel the running encode session.
pub fn queue_cancel(shared: &SharedState) -> (u16, Value) {
    let mut state = lock(shared);
    if let Some(session) = state.session.as_ref().filter(|_| state.encoding_active) {
        session
            .cancel_flag
            .store(true, std::sync::atomic::Ordering::Release);
        let ready = state.queue.state.ready_count();
        state.queue.state.total_jobs_to_encode =
            state.queue.state.encoding_progress_done + 1 + ready;
        let mut skipped = 0;
        for job in &mut state.queue.state.jobs {
            if !matches!(job.status, JobStatus::Ready) {
                continue;
            }
            job.status = JobStatus::Skipped {
                reason: "Cancelled".to_string(),
            };
            skipped += 1;
        }
        state.queue.state.count_cancelled(skipped);
        state.queue.state.encoding_progress_done += skipped;
    }
    (200, json!({"ok": true}))
}

/// Stop in-flight probes. Jobs already configured or encoding are left alone.
pub fn queue_cancel_analysis(shared: &SharedState) -> (u16, Value) {
    let mut state = lock(shared);
    state
        .analysis_cancel
        .store(true, std::sync::atomic::Ordering::Release);
    let mut skipped = 0;
    for job in &mut state.queue.state.jobs {
        if job.status.awaits_analysis() {
            job.status = JobStatus::Skipped {
                reason: "Cancelled".to_string(),
            };
            skipped += 1;
        }
    }
    state.queue.state.count_cancelled(skipped);
    (200, json!({"ok": true, "skipped": skipped}))
}

/// Drop all jobs in terminal states. When one of them is a ripped title, its
/// rip is deleted too, and the request must carry `"confirm": true`; without
/// it the answer is 409 with `needs_confirm` and nothing is removed.
pub fn queue_clear_finished(shared: &SharedState, body: &Value) -> (u16, Value) {
    let mut state = lock(shared);
    let finished: Vec<(u64, Option<PathBuf>)> = state
        .queue
        .jobs_with_ids()
        .filter(|(_, job)| job.status.is_terminal())
        .map(|(id, job)| (id, job.temporary.then(|| job.path.clone())))
        .collect();
    let confirmed = body.get("confirm").and_then(Value::as_bool) == Some(true);
    if !confirmed && finished.iter().any(|(_, path)| path.is_some()) {
        let lang = state.config.language;
        return (
            409,
            json!({
                "error": t(lang, Msg::ClearFinishedRipPrompt),
                "needs_confirm": true,
            }),
        );
    }
    let removed = finished.len();
    let mut staged = Vec::new();
    for (id, path) in finished {
        state.queue.remove(id);
        staged.extend(path);
    }
    let root = crate::disc::staging::staging_root(&state.config);
    drop(state);
    // Deletion runs with the lock released.
    for path in staged {
        crate::disc::staging::discard_staged(&root, &path);
    }
    (200, json!({"removed": removed}))
}

/// Server-side file browser: list one directory level.
pub fn fs_browse(shared: &SharedState, path: &str, show_hidden: bool) -> (u16, Value) {
    let (browse_root, lang) = {
        let state = lock(shared);
        (
            state.config.daemon.browse_root.clone(),
            state.config.language,
        )
    };
    let requested = if path.is_empty() {
        // With a root configured, that is where browsing starts.
        if browse_root.is_empty() {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map_or_else(|| PathBuf::from("/"), PathBuf::from)
        } else {
            PathBuf::from(&browse_root)
        }
    } else {
        PathBuf::from(path)
    };

    let Some(dir) = confined_path(&requested, &browse_root) else {
        return (403, json!({"error": t(lang, Msg::ErrOutsideBrowseRoot)}));
    };

    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            return (
                400,
                json!({"error": t(lang, Msg::ErrReadDirectory).replace("{error}", &e.to_string())}),
            );
        }
    };

    let mut dirs: Vec<Value> = Vec::new();
    let mut files: Vec<Value> = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let entry_path = entry.path();
        // is_dir/is_file follow symlinks, so linked media is listed like
        // anything else. One escaping the browse root is rejected on the way in.
        if entry_path.is_dir() {
            if within_root(&entry_path, &browse_root) {
                dirs.push(json!({"name": name, "symlink": entry_path.is_symlink()}));
            }
        } else if entry_path.is_file() && within_root(&entry_path, &browse_root) {
            let size = entry.metadata().ok().map(|m| m.len());
            files.push(json!({
                "name": name,
                "size": size,
                "is_video": is_video_file(&entry_path),
                "is_iso": crate::disc::is_iso(&entry_path),
            }));
        }
    }
    let by_name = |a: &Value, b: &Value| {
        let a = a["name"].as_str().unwrap_or("").to_lowercase();
        let b = b["name"].as_str().unwrap_or("").to_lowercase();
        a.cmp(&b)
    };
    dirs.sort_by(by_name);
    files.sort_by(by_name);

    (
        200,
        json!({
            "path": dir.to_string_lossy(),
            // No ".." out of the browse root.
            "parent": dir
                .parent()
                .filter(|parent| within_root(parent, &browse_root))
                .map(Path::to_string_lossy),
            "dirs": dirs,
            "files": files,
        }),
    )
}

/// Serialize the configuration with the auth token blanked out. The token
/// guards this endpoint and never travels back out of it.
fn redacted(config: &AppConfig) -> Value {
    let mut value = serde_json::to_value(config).unwrap_or_else(|_| json!({}));
    if let Some(token) = value.pointer_mut("/daemon/auth_token") {
        *token = json!("");
    }
    value
}

// Disc ripping. The drive is attached to this machine; a drive or title is
// named by an id this server handed out, and a disc folder or image by a path
// confined to `browse_root`.

/// Refuses a rip while the settings name a codec that takes no disc titles.
fn rip_refusal(state: &DaemonState) -> Option<(u16, Value)> {
    state.live_codec().is_experimental().then(|| {
        (
            409,
            json!({"error": t(state.config.language, Msg::ErrExperimentalDisc)}),
        )
    })
}

/// Why no disc operation can start now: the daemon is stopping, or the drive
/// is in use.
fn disc_refusal(state: &DaemonState) -> Option<(u16, Value)> {
    if state
        .shutting_down
        .load(std::sync::atomic::Ordering::SeqCst)
    {
        return Some((503, json!({"error": "daemon is shutting down"})));
    }
    state.disc.active.then(|| {
        (
            409,
            json!({"error": t(state.config.language, Msg::DiscOperationRunning)}),
        )
    })
}

/// Every drive `MakeMKV` reports, and the label of whatever is loaded. The ids
/// in the response are the only ones the other endpoints accept.
pub fn discs_list(shared: &SharedState) -> (u16, Value) {
    // The listing claims the drive the same way a scan or rip does: one
    // makemkvcon at a time.
    let (config, cancel) = {
        let mut state = lock(shared);
        if let Some(refusal) = disc_refusal(&state) {
            return refusal;
        }
        state.disc.active = true;
        state.disc.listing = true;
        state.disc.error = None;
        state.disc.titles.clear();
        state.disc.disc_type = None;
        state.disc.scanned_source = None;
        let cancel = Arc::new(AtomicBool::new(false));
        state.disc.cancel_flag = Some(cancel.clone());
        (state.config.clone(), cancel)
    };
    let _claim = DiscClaim(shared.clone());

    let bin = match crate::disc::find_makemkvcon(&config) {
        Ok(bin) => bin,
        Err(e) => return disc_failure(&e, config.language),
    };
    // Listing takes a second or two and holds no lock.
    let drives = match crate::disc::list_drives(&bin, &cancel) {
        Ok(drives) => drives,
        Err(e) => return disc_failure(&e, config.language),
    };

    let payload: Vec<Value> = drives
        .iter()
        .map(|drive| {
            json!({
                "id": drive.id,
                "name": drive.name,
                "disc_label": drive.disc_label,
            })
        })
        .collect();
    lock(shared).disc.drives = drives;
    (200, json!({ "drives": payload }))
}

/// Holds `disc.active` for the duration of a drive listing.
struct DiscClaim(SharedState);

impl Drop for DiscClaim {
    fn drop(&mut self) {
        let mut state = lock(&self.0);
        state.disc.active = false;
        state.disc.listing = false;
        state.disc.cancel_flag = None;
    }
}

/// Start scanning a drive (`{"drive": N}`) or a disc folder on disk
/// (`{"folder": "<path>"}`). The titles arrive in `/api/status`.
pub fn discs_scan(shared: &SharedState, disc_tx: &Sender<DiscEvent>, body: &Value) -> (u16, Value) {
    // The folder and binary checks touch the filesystem and run with no lock
    // held, against a snapshot.
    let (config, drives) = {
        let state = lock(shared);
        if state.disc.active {
            return (
                409,
                json!({"error": t(state.config.language, Msg::DiscOperationRunning)}),
            );
        }
        (state.config.clone(), state.disc.drives.clone())
    };

    let source = if let Some(folder) = body.get("folder").and_then(Value::as_str) {
        // The same boundary the file browser enforces: a client cannot read a
        // disc from outside the browse root.
        let Some(path) = confined_path(Path::new(folder), &config.daemon.browse_root) else {
            return (
                403,
                json!({"error": t(config.language, Msg::ErrOutsideBrowseRoot)}),
            );
        };
        match crate::disc::DiscSource::folder(path) {
            Ok(source) => source,
            Err(e) => return disc_failure(&e, config.language),
        }
    } else {
        let Some(drive) = body.get("drive").and_then(Value::as_u64).and_then(as_id) else {
            return (400, json!({"error": "missing or invalid 'drive'"}));
        };
        let Some(disc_drive) = drives.into_iter().find(|known| known.id == drive) else {
            return (400, json!({"error": "unknown drive id"}));
        };
        crate::disc::DiscSource::Drive(disc_drive)
    };

    let bin = match crate::disc::find_makemkvcon(&config) {
        Ok(bin) => bin,
        Err(e) => return disc_failure(&e, config.language),
    };

    let mut state = lock(shared);
    if let Some(refusal) = disc_refusal(&state) {
        return refusal;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    if let Some(previous) = state.disc_worker.take() {
        // `active` was false, so the previous run has settled; its handle is
        // joined before the next run is armed.
        let _ = previous.join();
    }
    state.disc.cancel_flag = Some(cancel.clone());
    state.disc.active = true;
    state.disc.scanning = true;
    state.disc.error = None;
    state.disc.titles.clear();
    state.disc.disc_type = None;
    state.disc.scanned_source = Some(source.clone());
    state.disc_worker = Some(crate::disc::worker::spawn_scan(
        bin,
        source,
        &cancel,
        disc_tx.clone(),
    ));
    (200, json!({"ok": true}))
}

/// Extract the named titles, one after another, into the staging directory.
#[allow(clippy::too_many_lines)]
pub fn discs_rip(shared: &SharedState, disc_tx: &Sender<DiscEvent>, body: &Value) -> (u16, Value) {
    let Some(requested) = body.get("titles").and_then(Value::as_array) else {
        return (400, json!({"error": "missing 'titles'"}));
    };
    let ids: Option<Vec<u32>> = requested
        .iter()
        .map(|value| value.as_u64().and_then(as_id))
        .collect();
    let Some(ids) = ids.filter(|ids| !ids.is_empty()) else {
        return (
            400,
            json!({"error": "'titles' must be a non-empty list of ids"}),
        );
    };

    // The folder, destination and binary checks touch the filesystem and run
    // with no lock held, against a snapshot.
    let (scanned_source, scanned_titles, config) = {
        let state = lock(shared);
        if let Some(refusal) = rip_refusal(&state) {
            return refusal;
        }
        if state.disc.active {
            return (
                409,
                json!({"error": t(state.config.language, Msg::DiscOperationRunning)}),
            );
        }
        (
            state.disc.scanned_source.clone(),
            state.disc.titles.clone(),
            state.config.clone(),
        )
    };
    let Some(source) = scanned_source.filter(|scanned| match scanned {
        crate::disc::DiscSource::Drive(drive) => {
            body.get("drive").and_then(Value::as_u64).and_then(as_id) == Some(drive.id)
        }
        crate::disc::DiscSource::Folder(path) => body
            .get("folder")
            .and_then(Value::as_str)
            .and_then(|folder| confined_path(Path::new(folder), &config.daemon.browse_root))
            .is_some_and(|folder| folder == *path),
    }) else {
        return (
            400,
            json!({"error": t(config.language, Msg::ErrScanDiscFirst)}),
        );
    };
    // Only titles this server reported, and each of them once.
    let mut titles = Vec::new();
    for id in &ids {
        let Some(title) = scanned_titles.iter().find(|title| title.id == *id) else {
            return (400, json!({"error": format!("unknown title id {id}")}));
        };
        if titles
            .iter()
            .any(|kept: &crate::disc::DiscTitle| kept.id == *id)
        {
            return (
                400,
                json!({"error": format!("title id {id} is listed twice")}),
            );
        }
        titles.push(title.clone());
    }
    if let Err(e) = crate::disc::staging::require_destination(&config) {
        return disc_failure(&e, config.language);
    }
    let bin = match crate::disc::find_makemkvcon(&config) {
        Ok(bin) => bin,
        Err(e) => return disc_failure(&e, config.language),
    };

    let mut state = lock(shared);
    if let Some(refusal) = disc_refusal(&state) {
        return refusal;
    }
    if let Some(refusal) = rip_refusal(&state) {
        return refusal;
    }
    if state.disc.scanned_source.as_ref() != Some(&source) {
        return (
            400,
            json!({"error": t(config.language, Msg::ErrScanDiscFirst)}),
        );
    }
    let config = state.config.clone();
    if non_blank(config.output.output_directory.as_deref()).is_none() {
        return disc_failure(&crate::disc::DiscError::NoDestination, config.language);
    }

    state.queue.state.reset_session_if_finished();

    // Each title is a queue job from the start and renders in the queue table
    // like everything else. Its path is the title's name until the file it
    // extracts to is known.
    let job_ids: Vec<u64> = titles
        .iter()
        .map(|title| {
            let mut job = EncodingJob::new(PathBuf::from(title.name.clone()));
            job.status = JobStatus::Ripping { progress: 0.0 };
            job.temporary = true;
            state.queue.push(job)
        })
        .collect();

    let cancel = Arc::new(AtomicBool::new(false));
    if let Some(previous) = state.disc_worker.take() {
        let _ = previous.join();
    }
    state.disc.cancel_flag = Some(cancel.clone());
    state.disc.active = true;
    state.disc.scanning = false;
    state.disc.error = None;
    state.disc.job_ids.clone_from(&job_ids);
    state.disc_worker = Some(crate::disc::worker::spawn_rips(
        bin,
        config,
        source,
        titles,
        &cancel,
        disc_tx.clone(),
    ));
    (200, json!({"ok": true, "jobs": job_ids}))
}

/// Stop the running scan or rip. The run reports its own cancellation.
pub fn discs_cancel(shared: &SharedState) -> (u16, Value) {
    lock(shared).disc.cancel();
    (200, json!({"ok": true}))
}

/// Ids are `u32` on the wire; anything wider was never handed out.
fn as_id(value: u64) -> Option<u32> {
    u32::try_from(value).ok()
}

/// A disc failure in the user's language, with the status that fits it.
fn disc_failure(error: &crate::disc::DiscError, lang: crate::i18n::Language) -> (u16, Value) {
    let status = match error {
        crate::disc::DiscError::NotInstalled
        | crate::disc::DiscError::NoDrive
        | crate::disc::DiscError::DriveEmpty
        | crate::disc::DiscError::NoDestination
        | crate::disc::DiscError::NotADiscFolder => 400,
        crate::disc::DiscError::PermissionDenied => 403,
        crate::disc::DiscError::Cancelled => 409,
        _ => 500,
    };
    (status, json!({"error": error.message(lang)}))
}

/// Read the full configuration, minus the auth token.
pub fn settings_get(shared: &SharedState) -> Value {
    redacted(&lock(shared).config)
}

/// Report host-level settings capabilities for the current connection.
pub fn settings_access(local_request: bool) -> Value {
    json!({ "local": local_request })
}

/// Overlay `patch` onto `base`: objects merge key by key, and any other value
/// replaces what `base` holds.
fn overlay_json(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(base), Value::Object(patch)) => {
            for (key, value) in patch {
                overlay_json(base.entry(key.clone()).or_insert(Value::Null), value);
            }
        }
        (base, patch) => *base = patch.clone(),
    }
}

/// Merge client settings onto the live config, keeping live values for keys
/// the client leaves out and host-sensitive fields for remote requests.
fn merged_settings(
    body: &Value,
    live: &AppConfig,
    local_request: bool,
) -> Result<AppConfig, String> {
    let mut merged = serde_json::to_value(live).map_err(|e| format!("invalid settings: {e}"))?;
    overlay_json(&mut merged, body);
    let mut config: AppConfig =
        serde_json::from_value(merged).map_err(|e| format!("invalid settings: {e}"))?;
    if local_request {
        config.daemon.browse_root = config.daemon.browse_root.trim().to_string();
        config.daemon.auth_token = config.daemon.auth_token.trim().to_string();
        if config.daemon.auth_token.is_empty() {
            config.daemon.auth_token.clone_from(&live.daemon.auth_token);
        }
        config.disc.makemkvcon_path =
            non_blank(config.disc.makemkvcon_path.as_deref()).map(str::to_string);
        config.disc.staging_directory =
            non_blank(config.disc.staging_directory.as_deref()).map(str::to_string);
        config.normalize_changed_host_paths(live)?;
    } else {
        config.daemon = live.daemon.clone();
        config.disc = live.disc.clone();
    }
    config.validate_settings()?;
    config.sanitize();
    let directory = config
        .output
        .output_directory
        .as_deref()
        .filter(|dir| !dir.is_empty());
    if directory.is_none() && !config.output.same_directory {
        return Err(t(config.language, Msg::OutputDirectoryInvalid).to_string());
    }
    // Ripped files encode into the output directory whatever `same_directory` says.
    // A directory unchanged from the live config, under the same browse root, is
    // kept as is; `settings_post` warns when it no longer exists.
    if let Some(directory) = directory
        && (live.output.output_directory.as_deref() != Some(directory)
            || live.daemon.browse_root != config.daemon.browse_root)
    {
        let root = &config.daemon.browse_root;
        let Some(path) = confined_path(Path::new(directory), root).filter(|path| path.is_dir())
        else {
            let msg = if root.is_empty() {
                Msg::OutputDirectoryInvalid
            } else {
                Msg::OutputDirectoryOutsideBrowseRoot
            };
            return Err(t(config.language, msg).to_string());
        };
        config.output.output_directory = Some(path.to_string_lossy().into_owned());
    }
    Ok(config)
}

/// Write `live` back to `config.toml` after a refused save: 409 with `error`,
/// or 500 when `live` cannot be written.
fn restore_live_settings(live: &AppConfig, error: &str) -> (u16, Value) {
    match live.save() {
        Ok(()) => (409, json!({"error": error})),
        Err(e) => {
            tracing::error!("Refused settings remain in config.toml; restoring failed: {e}");
            (
                500,
                json!({"error": format!(
                    "{}: {e}",
                    t(live.language, Msg::SettingsRestoreFailed)
                )}),
            )
        }
    }
}

/// Held by settings writes from the snapshot of the live config through its
/// save and commit.
static SETTINGS_WRITES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Replace the configuration: sanitize, persist to config.toml, and swap the
/// live copy. Changes apply from the next analysis/encode.
pub fn settings_post(shared: &SharedState, body: &Value, local_request: bool) -> (u16, Value) {
    let _writing = SETTINGS_WRITES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // Merging, the browse-root check and the config write all touch the
    // filesystem and run with no lock held, against a snapshot of the live
    // config and the queued paths.
    let (live, job_paths, bound_publicly) = {
        let state = lock(shared);
        let paths: Vec<(PathBuf, Option<PathBuf>, bool)> = state
            .queue
            .state
            .jobs
            .iter()
            // Finished jobs may have had their source deleted.
            .filter(|job| !job.status.is_terminal())
            .map(|job| (job.path.clone(), job.output_path.clone(), job.temporary))
            .collect();
        (state.config.clone(), paths, state.bound_publicly)
    };
    let config = match merged_settings(body, &live, local_request) {
        Ok(config) => config,
        Err(e) => return (400, json!({"error": e})),
    };
    if bound_publicly && config.daemon.browse_root.is_empty() {
        return (
            400,
            json!({"error": t(config.language, Msg::BrowseRootRequired)}),
        );
    }
    if let Some(error) = crate::config::queue_conflict(&live, &config, &job_paths, within_root) {
        return (409, json!({"error": error}));
    }
    let codec = config.encoder.codec();
    if let Some(error) = codec_conflict(&lock(shared), codec) {
        return (409, json!({"error": error}));
    }
    // Other settings stay editable while the codec in use is unavailable.
    if config.encoder != live.encoder || config.output.container != live.output.container {
        let container = config.output.for_codec(codec).container;
        if let Some(error) = lock(shared).output_refusal(codec, &container) {
            return (409, json!({"error": error}));
        }
    }
    let encoder_available = (config.encoder != live.encoder)
        .then(|| crate::utils::DependencyStatus::encoder_available(config.encoder.ffmpeg_name()));
    if let Err(e) = config.save() {
        return (500, json!({"error": format!("failed to save: {e}")}));
    }
    let output_directory_missing = config
        .output
        .output_directory
        .as_deref()
        .is_some_and(|dir| !dir.is_empty() && !Path::new(dir).is_dir());
    let mut state = lock(shared);
    // Jobs queued since the snapshot are compared by path prefix, without
    // touching the filesystem.
    let queued_since: Vec<(PathBuf, Option<PathBuf>, bool)> = state
        .queue
        .state
        .jobs
        .iter()
        .filter(|job| {
            !job.status.is_terminal() && !job_paths.iter().any(|(path, ..)| *path == job.path)
        })
        .map(|job| (job.path.clone(), job.output_path.clone(), job.temporary))
        .collect();
    if let Some(error) =
        crate::config::queue_conflict(&live, &config, &queued_since, |path, root| {
            root.is_empty() || path.starts_with(root)
        })
    {
        drop(state);
        return restore_live_settings(&live, error);
    }
    if let Some(error) = codec_conflict(&state, config.encoder.codec()) {
        drop(state);
        return restore_live_settings(&live, error);
    }
    let output_changed = state.config.output != config.output;
    let mut saved = redacted(&config);
    if let Some(warning) =
        save_warning(config.language, output_directory_missing, encoder_available)
    {
        saved["_warning"] = json!(warning);
    }
    let previous_codec = state.live_codec();
    state.config = config;
    let live = state.live_codec();
    if let Some(available) = encoder_available {
        state.deps.encoder = available;
    }
    let retargeted = live != previous_codec;
    if output_changed || retargeted {
        let output = state.config.output.clone();
        let encoder = state.config.encoder;
        for job in &mut state.queue.state.jobs {
            if retargeted {
                job.retarget(live, &output, encoder);
            } else if matches!(job.status, JobStatus::AwaitingConfig | JobStatus::Ready) {
                job.generate_output_path(&output, live);
            }
        }
        make_output_paths_unique(&mut state.queue.state.jobs);
    }
    (200, saved)
}

/// What a successful save should warn about. `encoder_available` is `None` when
/// the encoder did not change.
fn save_warning(
    lang: crate::i18n::Language,
    output_directory_missing: bool,
    encoder_available: Option<bool>,
) -> Option<String> {
    let warnings: Vec<&str> = [
        (output_directory_missing, Msg::OutputDirectoryMissing),
        (encoder_available == Some(false), Msg::EncoderUnavailable),
    ]
    .into_iter()
    .filter(|(applies, _)| *applies)
    .map(|(_, warning)| t(lang, warning))
    .collect();
    (!warnings.is_empty()).then(|| warnings.join(" · "))
}

/// Install or remove the user-level daemon autostart service.
pub fn settings_service_post(
    shared: &SharedState,
    body: &Value,
    local_request: bool,
) -> (u16, Value) {
    if !local_request {
        return (
            403,
            json!({"error": t(lock(shared).config.language, Msg::ErrAutostartLocalOnly)}),
        );
    }
    if !crate::daemon::service::supported() {
        return (
            400,
            json!({"error": "autostart is not supported on this platform"}),
        );
    }
    let Some(enabled) = body.get("enabled").and_then(Value::as_bool) else {
        return (400, json!({"error": "enabled must be a boolean"}));
    };
    let _writing = SETTINGS_WRITES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let result = if enabled {
        crate::daemon::service::install().map(|_| ())
    } else {
        crate::daemon::service::uninstall_keep_running()
    };
    match result {
        Ok(()) => (200, json!({"enabled": crate::daemon::service::installed()})),
        Err(error) => (500, json!({"error": error.to_string()})),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::{Msg, fs_browse};
    use super::{
        RecursiveScanGuard, queue_cancel, queue_cancel_analysis, queue_clear_finished,
        queue_move_up, queue_remove, queue_retry, queue_skip, settings_access, tracks_editable,
        within_root,
    };
    use super::{SharedState, Value, json, queue_add};
    use super::{snapshot, snapshot_wait};
    use crate::config::{AppConfig, DaemonConfig};
    use crate::daemon::client::parse_snapshot;
    use crate::daemon::state::{DaemonState, EncodeSession, lock};
    use crate::queue::{EncodingJob, JobStatus};
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    fn shared_with_two_jobs() -> (SharedState, Vec<u64>) {
        let mut state = DaemonState::new(AppConfig::default());
        let a = state
            .queue
            .push(EncodingJob::new(PathBuf::from("/nonexistent/a.mkv")));
        let b = state
            .queue
            .push(EncodingJob::new(PathBuf::from("/nonexistent/b.mkv")));
        (Arc::new(Mutex::new(state)), vec![a, b])
    }

    fn set_status(shared: &SharedState, index: usize, status: JobStatus) {
        lock(shared).queue.state.jobs[index].status = status;
    }

    #[test]
    fn snapshot_carries_ids_progress_and_version() {
        let (shared, ids) = shared_with_two_jobs();
        set_status(&shared, 1, JobStatus::Encoding { progress: 42.5 });

        let (body, _, _) = snapshot(&shared);

        assert_eq!(
            body["progress"],
            serde_json::json!([{"id": ids[1], "progress": 42.5}])
        );
        assert_eq!(body["queue"]["ids"], serde_json::json!(ids));
        assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn the_tag_is_stable_while_nothing_changes_and_moves_when_a_job_does() {
        let (shared, _) = shared_with_two_jobs();
        let (_, first, _) = snapshot(&shared);
        let (_, second, _) = snapshot(&shared);
        assert_eq!(first, second);
        assert_eq!(first.len(), 16);

        set_status(&shared, 0, JobStatus::Done);
        let (_, third, _) = snapshot(&shared);
        assert_ne!(first, third);
    }

    #[test]
    fn taken_ms_never_goes_back_and_stays_out_of_the_tag() {
        let (shared, _) = shared_with_two_jobs();
        let (_, first_tag, first_ms) = snapshot(&shared);
        let (_, second_tag, second_ms) = snapshot(&shared);
        assert_eq!(first_tag, second_tag);
        assert!(second_ms >= first_ms);

        set_status(&shared, 0, JobStatus::Done);
        let (body, third_tag, third_ms) = snapshot(&shared);
        assert_ne!(first_tag, third_tag);
        assert!(third_ms >= second_ms);
        assert!(body.get("taken_ms").is_none());
        assert!(body.get("tag").is_none());
    }

    #[test]
    fn the_snapshot_carries_the_state_instance() {
        let (shared, _) = shared_with_two_jobs();
        lock(&shared).instance = 0xDEAD_BEEF_0000_0001;
        let (body, _, _) = snapshot(&shared);
        assert_eq!(body["instance"], json!(0xDEAD_BEEF_0000_0001_u64));
    }

    #[test]
    fn a_stale_since_answers_at_once() {
        let (shared, _) = shared_with_two_jobs();
        let body = snapshot_wait(
            &shared,
            Some("nope"),
            Duration::from_millis(10),
            Duration::from_secs(60),
        );
        assert_ne!(body["tag"], "nope");
        assert!(body["taken_ms"].is_u64());
    }

    #[test]
    fn a_current_since_times_out_with_the_same_tag() {
        let (shared, _) = shared_with_two_jobs();
        let (_, tag, _) = snapshot(&shared);
        let body = snapshot_wait(
            &shared,
            Some(&tag),
            Duration::from_millis(1),
            Duration::from_millis(5),
        );
        assert_eq!(body["tag"], tag.as_str());
    }

    #[test]
    fn a_change_during_the_wait_wakes_it() {
        let (shared, _) = shared_with_two_jobs();
        let (_, tag, _) = snapshot(&shared);
        let waiter = {
            let shared = shared.clone();
            let tag = tag.clone();
            std::thread::spawn(move || {
                snapshot_wait(
                    &shared,
                    Some(&tag),
                    Duration::from_millis(1),
                    Duration::from_secs(60),
                )
            })
        };
        let mut spins = 0_u32;
        while lock(&shared).waiting_snapshots == 0 {
            assert!(
                !waiter.is_finished(),
                "the waiter returned before it waited"
            );
            spins += 1;
            assert!(spins < 60_000, "the waiter never started waiting");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        set_status(&shared, 0, JobStatus::Done);
        let body = waiter.join().expect("the waiting thread");
        assert_ne!(body["tag"], tag.as_str());
    }

    #[test]
    fn settings_access_reports_only_whether_the_request_is_local() {
        assert_eq!(settings_access(true), serde_json::json!({"local": true}));
        assert_eq!(settings_access(false), serde_json::json!({"local": false}));
    }

    #[test]
    fn clearing_a_finished_rip_needs_confirmation() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(PathBuf::from("/nonexistent/rip-1-ab/title_t00.mkv"));
        job.status = JobStatus::DoneWithVmaf { score: 96.0 };
        job.temporary = true;
        state.queue.push(job);
        let shared = Arc::new(Mutex::new(state));

        let (code, body) = queue_clear_finished(&shared, &serde_json::json!({}));
        assert_eq!(code, 409);
        assert_eq!(body["needs_confirm"], true);
        assert_eq!(lock(&shared).queue.state.jobs.len(), 1);

        let (code, body) = queue_clear_finished(&shared, &serde_json::json!({"confirm": true}));
        assert_eq!(code, 200);
        assert_eq!(body["removed"], 1);
        assert!(lock(&shared).queue.state.jobs.is_empty());
    }

    /// A confirmed clear deletes the rip's staging directory; an unconfirmed
    /// one leaves it where it is.
    #[cfg(unix)]
    #[test]
    fn clearing_a_finished_rip_deletes_its_staging_directory() {
        let root = std::env::temp_dir().join(format!("av1c_clear_stage_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let staged = crate::disc::staging::staged_rip(&root, std::process::id());

        let mut config = AppConfig::default();
        config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
        let mut state = DaemonState::new(config);
        let mut job = EncodingJob::new(staged.clone());
        job.status = JobStatus::DoneWithVmaf { score: 96.0 };
        job.temporary = true;
        state.queue.push(job);
        let shared = Arc::new(Mutex::new(state));

        assert_eq!(queue_clear_finished(&shared, &serde_json::json!({})).0, 409);
        assert!(staged.exists(), "an unconfirmed clear keeps the rip");

        assert_eq!(
            queue_clear_finished(&shared, &serde_json::json!({"confirm": true})).0,
            200
        );
        assert!(!staged.exists());
        assert!(!staged.parent().unwrap().exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    /// A folder of its own for one test, removed when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("av1c_{name}_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir.canonicalize().unwrap())
        }

        fn file(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, name).unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn cancelled() -> JobStatus {
        JobStatus::Skipped {
            reason: "Cancelled".into(),
        }
    }

    fn failed() -> JobStatus {
        JobStatus::Error {
            message: "ffmpeg failed".into(),
        }
    }

    /// A job analysed from `path` whose encode ended with `status`.
    fn ended_job(path: &std::path::Path, status: JobStatus) -> EncodingJob {
        use crate::queue::SourceIdentity;
        let mut job = EncodingJob::new(path.to_path_buf());
        job.metadata = Some(crate::analyzer::VideoMetadata {
            width: 1920,
            height: 1080,
            hdr_type: crate::analyzer::HdrType::Sdr,
            dv_profile: None,
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: "h264".to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 1.0,
        });
        job.source_identity = SourceIdentity::from_path(path).ok();
        job.track_selection.audio_indices = vec![2];
        job.crf = Some(30);
        job.output_size = Some(5);
        job.source_kept_vmaf = Some(80.0);
        job.output_path = Some(path.with_extension("old"));
        job.status = status;
        job
    }

    fn sharing(config: AppConfig, jobs: Vec<EncodingJob>) -> (SharedState, Vec<u64>) {
        let mut state = DaemonState::new(config);
        let ids = jobs.into_iter().map(|job| state.queue.push(job)).collect();
        (Arc::new(Mutex::new(state)), ids)
    }

    /// Retries `ids`: the counts in the reply, and what the prober was sent.
    fn retry(shared: &SharedState, ids: &[u64]) -> ((u64, u64), Vec<u64>) {
        let (probe_tx, probe_rx) = mpsc::channel();
        let (code, body) = queue_retry(shared, &probe_tx, &json!({"ids": ids}));
        assert_eq!(code, 200, "{body}");
        let count = |key: &str| body[key].as_u64().unwrap();
        let probed = probe_rx.try_iter().map(|(id, _)| id).collect();
        ((count("retried"), count("refused")), probed)
    }

    fn job(shared: &SharedState, id: u64) -> EncodingJob {
        lock(shared).queue.job_by_id(id).unwrap().clone()
    }

    #[test]
    fn a_failed_job_keeps_its_track_choices_when_retried() {
        let folder = Folder::new("retry_keeps");
        for status in [failed(), cancelled()] {
            let path = folder.file("a.mkv");
            let (shared, ids) = sharing(AppConfig::default(), vec![ended_job(&path, status)]);

            assert_eq!(retry(&shared, &ids), ((1, 0), vec![]));

            let job = job(&shared, ids[0]);
            assert!(matches!(job.status, JobStatus::Ready));
            assert_eq!(job.track_selection.audio_indices, [2]);
            assert!(job.metadata.is_some());
            assert_eq!((job.crf, job.output_size), (None, None));
            assert_eq!(job.source_kept_vmaf, None);
            assert_eq!(job.path, path);
            assert_eq!(job.output_path, Some(folder.0.join("a_av1.mkv")));
        }
    }

    #[test]
    fn a_replaced_source_is_analysed_again_when_retried() {
        let folder = Folder::new("retry_replaced");
        let path = folder.file("a.mkv");
        let old = ended_job(&path, failed());
        std::fs::write(&path, "another film").unwrap();
        let (shared, ids) = sharing(AppConfig::default(), vec![old]);

        assert_eq!(retry(&shared, &ids), ((1, 0), ids.clone()));

        let job = job(&shared, ids[0]);
        assert!(matches!(job.status, JobStatus::Analyzing));
        assert!(job.metadata.is_none() && job.source_identity.is_none());
        assert_eq!(job.track_selection.audio_indices, [0; 0]);
        assert_eq!(job.output_path, None);
        assert_eq!(job.source_size, Some(12));
    }

    #[test]
    fn a_job_that_never_finished_analysis_is_analysed_again_when_retried() {
        let folder = Folder::new("retry_unanalysed");
        let mut unread = EncodingJob::new(folder.file("a.mkv"));
        unread.status = cancelled();
        let (shared, ids) = sharing(AppConfig::default(), vec![unread]);
        assert_eq!(retry(&shared, &ids), ((1, 0), ids.clone()));
        assert!(matches!(job(&shared, ids[0]).status, JobStatus::Analyzing));

        // Without a prober the job fails again instead of waiting forever.
        lock(&shared).queue.job_by_id_mut(ids[0]).unwrap().status = failed();
        let (probe_tx, probe_rx) = mpsc::channel();
        drop(probe_rx);
        let (_, body) = queue_retry(&shared, &probe_tx, &json!({"ids": ids}));
        assert_eq!(body, json!({"retried": 0, "refused": 1}));
        assert!(matches!(
            job(&shared, ids[0]).status,
            JobStatus::Error { .. }
        ));
    }

    #[test]
    fn retry_refuses_jobs_it_cannot_repeat() {
        let folder = Folder::new("retry_refuses");
        let outside = Folder::new("retry_refuses_outside");
        let mut config = AppConfig::default();
        config.daemon.browse_root = folder.0.to_string_lossy().into_owned();
        let make = |name: &str, status| ended_job(&folder.file(name), status);

        let missing = make("missing.mkv", failed());
        std::fs::remove_file(&missing.path).unwrap();
        let mut deleted = make("deleted.mkv", failed());
        deleted.source_deleted = true;
        let mut partial = make("partial.mkv", cancelled());
        partial.temporary = true;
        partial.metadata = None;
        let mut directory = make("directory.mkv", failed());
        directory.path.clone_from(&folder.0);
        let again = make("again.mkv", failed());
        let warning = JobStatus::QualityWarning {
            vmaf: 80.0,
            min_score: 70.0,
            threshold: 90.0,
        };
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut jobs = vec![
            make("done.mkv", JobStatus::Done),
            make("warning.mkv", warning),
            make("encoding.mkv", JobStatus::Encoding { progress: 1.0 }),
            missing,
            deleted,
            partial,
            directory,
            ended_job(&outside.file("outside.mkv"), failed()),
            again.clone(),
        ];
        #[cfg(unix)]
        {
            let link = folder.0.join("link.mkv");
            std::os::unix::fs::symlink(outside.0.join("outside.mkv"), &link).unwrap();
            jobs.push(ended_job(&link, failed()));
        }
        let refused = jobs.len() as u64;
        // Added again by hand, under another name for the same file.
        let mut queued = again;
        #[cfg(unix)]
        {
            queued.path = folder.0.join("same.mkv");
            std::fs::hard_link(folder.0.join("again.mkv"), &queued.path).unwrap();
        }
        queued.status = JobStatus::AwaitingConfig;
        jobs.push(queued);
        let (shared, ids) = sharing(config, jobs);
        lock(&shared).queue.state.error_count = 4;
        let before = serde_json::to_value(lock(&shared).queue.as_persistable()).unwrap();

        let asked = &ids[..ids.len() - 1];
        assert_eq!(retry(&shared, asked), ((0, refused), vec![]));

        let after = serde_json::to_value(lock(&shared).queue.as_persistable()).unwrap();
        assert_eq!(after, before);
        assert_eq!(retry(&shared, &[999]), ((0, 1), vec![]));

        let (probe_tx, _probe_rx) = mpsc::channel();
        for body in [json!({}), json!({"ids": 1}), json!({"ids": [1, "2"]})] {
            assert_eq!(queue_retry(&shared, &probe_tx, &body).0, 400, "{body}");
        }
        lock(&shared)
            .shutting_down
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let answer = queue_retry(&shared, &probe_tx, &json!({"ids": ids}));
        assert_eq!(answer.0, 503);
    }

    #[test]
    fn the_same_file_listed_twice_is_retried_once() {
        let folder = Folder::new("retry_twice");
        let twice = ended_job(&folder.file("a.mkv"), failed());
        let (shared, ids) = sharing(AppConfig::default(), vec![twice.clone(), twice]);

        // Naming a job twice does not count it as refused.
        assert_eq!(retry(&shared, &[ids[0], ids[0], ids[1]]).0, (1, 1));

        assert!(matches!(job(&shared, ids[0]).status, JobStatus::Ready));
        assert!(matches!(
            job(&shared, ids[1]).status,
            JobStatus::Error { .. }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn an_analysed_rip_can_be_retried_from_the_staging_folder() {
        let staging = Folder::new("retry_staging");
        let library = Folder::new("retry_library");
        let rip = |path: &std::path::Path, status| {
            let mut job = ended_job(path, status);
            job.temporary = true;
            job
        };
        let staged = crate::disc::staging::staged_rip(&staging.0, std::process::id());
        let mut config = AppConfig::default();
        config.daemon.browse_root = library.0.to_string_lossy().into_owned();
        config.disc.staging_directory = Some(staging.0.to_string_lossy().into_owned());
        let mut unconfirmed = rip(&staged, failed());
        unconfirmed.output_path = None;
        let jobs = vec![
            rip(&staged, cancelled()),
            rip(&library.file("film.mkv"), failed()),
            unconfirmed,
        ];
        let (shared, ids) = sharing(config, jobs);

        // Without an output folder a rip cannot be encoded.
        assert_eq!(retry(&shared, &ids).0, (0, 3));
        lock(&shared).config.output.output_directory =
            Some(library.0.to_string_lossy().into_owned());
        assert_eq!(retry(&shared, &ids[..2]).0, (1, 1));
        let retried = job(&shared, ids[0]);
        assert!(matches!(retried.status, JobStatus::Ready) && retried.temporary);
        assert_eq!(retried.path, staged);
        assert_eq!(retried.output_path.unwrap().parent(), Some(&*library.0));

        // Tracks that were never confirmed are asked for.
        lock(&shared).queue.remove(ids[0]);
        assert_eq!(retry(&shared, &ids[2..]).0, (1, 0));
        let status = job(&shared, ids[2]).status;
        assert!(matches!(status, JobStatus::AwaitingConfig), "{status:?}");
        assert!(staged.exists());
    }

    #[test]
    fn a_retry_keeps_the_request_to_preserve_dolby_vision() {
        use crate::analyzer::{DvMode, HdrType};
        let folder = Folder::new("retry_dv");
        // The source is kept only while the job still asks for Dolby Vision,
        // also under an encoder that has to convert it to HDR10.
        for encoder in [
            crate::config::Encoder::SvtAv1,
            crate::config::Encoder::Nvenc,
        ] {
            let mut film = ended_job(&folder.file("a.mkv"), failed());
            film.metadata.as_mut().unwrap().hdr_type = HdrType::DolbyVision;
            film.dv_mode = Some(DvMode::KeepDolbyVision);
            let config = AppConfig {
                encoder,
                ..AppConfig::default()
            };
            let (shared, ids) = sharing(config, vec![film]);
            assert_eq!(retry(&shared, &ids).0, (1, 0));
            let dv_mode = job(&shared, ids[0]).dv_mode;
            assert_eq!(dv_mode, Some(DvMode::KeepDolbyVision), "{encoder:?}");
        }
    }

    #[test]
    fn retry_takes_the_job_out_of_the_error_and_cancelled_counts() {
        let folder = Folder::new("retry_counts");
        for finished in [true, false] {
            let mut unread = EncodingJob::new(folder.file("c.mkv"));
            unread.status = failed();
            let other = if finished {
                JobStatus::Done
            } else {
                JobStatus::Ready
            };
            let jobs = vec![
                ended_job(&folder.file("a.mkv"), failed()),
                ended_job(&folder.file("b.mkv"), cancelled()),
                unread,
                ended_job(&folder.file("d.mkv"), failed()),
                ended_job(&folder.file("e.mkv"), other),
            ];
            let (shared, ids) = sharing(AppConfig::default(), jobs);
            {
                let queue = &mut lock(&shared).queue.state;
                queue.error_count = 3;
                queue.skipped_count = 2;
                queue.cancelled_count = 1;
                queue.converted_count = 1;
                queue.encoding_progress_done = 4;
            }
            assert_eq!(retry(&shared, &ids[..3]).0, (3, 0));
            let state = lock(&shared);
            let queue = &state.queue.state;
            let counts = [
                queue.error_count,
                queue.skipped_count,
                queue.cancelled_count,
                queue.converted_count,
                queue.encoding_progress_done,
            ];
            let expected = if finished { [0; 5] } else { [1, 1, 0, 1, 2] };
            assert_eq!(counts, expected, "finished: {finished}");
        }
    }

    #[test]
    fn retrying_an_older_failure_leaves_the_current_counts_alone() {
        let folder = Folder::new("retry_older");
        let old = [failed(), cancelled()]
            .into_iter()
            .zip(["a.mkv", "b.mkv"])
            .map(|(status, name)| ended_job(&folder.file(name), status))
            .collect();
        let (shared, ids) = sharing(AppConfig::default(), old);
        let counts = |shared: &SharedState| {
            let queue = &lock(shared).queue.state;
            [
                queue.error_count,
                queue.skipped_count,
                queue.cancelled_count,
                queue.encoding_progress_done,
            ]
        };
        let newer = {
            let mut state = lock(&shared);
            // Adding files to a finished queue starts new counts.
            state.queue.state.reset_session_if_finished();
            let ready = ended_job(&folder.file("d.mkv"), JobStatus::Ready);
            state.queue.push(ready);
            let newer = ended_job(&folder.file("c.mkv"), failed());
            state.queue.state.error_count = 1;
            state.queue.state.count_cancelled(1);
            state.queue.state.encoding_progress_done = 2;
            state.queue.push(newer)
        };
        assert_eq!(retry(&shared, &ids).0, (2, 0));
        assert_eq!(counts(&shared), [1, 1, 1, 2]);

        // Once retried, a job counts like any other.
        lock(&shared).queue.job_by_id_mut(ids[0]).unwrap().status = failed();
        lock(&shared).queue.state.error_count = 2;
        lock(&shared).queue.state.encoding_progress_done = 3;
        assert_eq!(retry(&shared, &[ids[0], newer]).0, (2, 0));
        assert_eq!(counts(&shared), [0, 1, 1, 1]);
    }

    #[test]
    fn a_skip_for_a_job_that_is_not_encoding_changes_nothing() {
        let (shared, ids) = shared_with_two_jobs();
        set_status(&shared, 0, JobStatus::Encoding { progress: 5.0 });
        set_status(&shared, 1, JobStatus::Ready);
        let flag = Arc::new(AtomicBool::new(false));
        {
            let mut state = lock(&shared);
            state.session = Some(EncodeSession {
                job_ids: vec![ids[0]],
                cancel_flag: flag.clone(),
            });
            state.encoding_active = true;
        }
        let set = || flag.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(queue_skip(&shared, &json!({"id": ids[1]})).0, 409);
        assert_eq!(queue_skip(&shared, &json!({"id": 999})).0, 404);
        assert_eq!(queue_skip(&shared, &json!({})).0, 400);
        assert!(!set());

        assert_eq!(
            queue_skip(&shared, &json!({"id": ids[0]})),
            (200, json!({"ok": true}))
        );
        assert!(set());
        assert!(matches!(job(&shared, ids[1]).status, JobStatus::Ready));
    }

    /// Cancelling analysis settles the jobs that were waiting or being probed
    /// and leaves everything else alone.
    #[test]
    fn cancelling_analysis_settles_only_the_unanalysed_jobs() {
        let mut state = DaemonState::new(AppConfig::default());
        for status in [
            JobStatus::Pending,
            JobStatus::Analyzing,
            JobStatus::Ready,
            JobStatus::DoneWithVmaf { score: 96.0 },
        ] {
            let mut job = EncodingJob::new(PathBuf::from("/x/in.mkv"));
            job.status = status;
            state.queue.push(job);
        }
        let encode = Arc::new(AtomicBool::new(false));
        let rip = Arc::new(AtomicBool::new(false));
        let mut active = EncodingJob::new(PathBuf::from("active.mkv"));
        active.status = JobStatus::Encoding { progress: 50.0 };
        state.session = Some(EncodeSession {
            job_ids: vec![state.queue.push(active)],
            cancel_flag: encode.clone(),
        });
        state.encoding_active = true;
        state.disc.active = true;
        state.disc.cancel_flag = Some(rip.clone());
        let shared = Arc::new(Mutex::new(state));

        let (code, body) = queue_cancel_analysis(&shared);
        assert!(!encode.load(std::sync::atomic::Ordering::Acquire));
        assert!(!rip.load(std::sync::atomic::Ordering::Acquire));

        assert_eq!((code, body["skipped"].as_u64()), (200, Some(2)));
        let state = lock(&shared);
        assert!(
            state
                .analysis_cancel
                .load(std::sync::atomic::Ordering::Acquire)
        );
        let statuses: Vec<&JobStatus> = state.queue.state.jobs.iter().map(|j| &j.status).collect();
        assert!(matches!(statuses[0], JobStatus::Skipped { .. }));
        assert!(matches!(statuses[1], JobStatus::Skipped { .. }));
        assert!(matches!(statuses[2], JobStatus::Ready));
        assert!(matches!(statuses[3], JobStatus::DoneWithVmaf { .. }));
        assert!(matches!(statuses[4], JobStatus::Encoding { .. }));
        assert_eq!(state.queue.state.cancelled_count, 2);
        assert_eq!(state.queue.state.skipped_count, 2);
    }

    /// The browser refuses a path outside the root, filters an entry that
    /// links out of it, and offers no parent at the root itself.
    #[cfg(unix)]
    #[test]
    fn fs_browse_stays_inside_the_browse_root() {
        let base = std::env::temp_dir().join(format!("av1c_browse_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let outside = base.join("outside");
        std::fs::create_dir_all(root.join("inside")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.mkv"), b"x").unwrap();
        std::fs::write(root.join("kept.mkv"), b"x").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("escape")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.mkv"), root.join("escape.mkv")).unwrap();

        let mut config = AppConfig::default();
        config.daemon.browse_root = root.to_string_lossy().into_owned();
        let shared: SharedState = Arc::new(Mutex::new(DaemonState::new(config)));

        let (code, body) = fs_browse(&shared, &outside.to_string_lossy(), false);
        assert_eq!(
            (code, &body["error"]),
            (
                403,
                &json!(crate::i18n::t(
                    crate::i18n::Language::English,
                    Msg::ErrOutsideBrowseRoot
                ))
            )
        );

        let (code, body) = fs_browse(&shared, &root.to_string_lossy(), false);
        assert_eq!(code, 200);
        assert_eq!(body["parent"], Value::Null, "no way out of the root");
        let names = |key: &str| -> Vec<String> {
            body[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| entry["name"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(names("dirs"), vec!["inside".to_string()]);
        assert_eq!(names("files"), vec!["kept.mkv".to_string()]);

        // A directory inside the root does offer its parent.
        let (code, body) = fs_browse(&shared, &root.join("inside").to_string_lossy(), false);
        assert_eq!(code, 200);
        assert_eq!(
            body["parent"],
            json!(root.canonicalize().unwrap().to_string_lossy())
        );

        let _ = std::fs::remove_dir_all(&base);
    }

    /// A folder inside the root holding a symlink out of it queues nothing,
    /// in both folder modes.
    #[cfg(unix)]
    #[test]
    fn adding_a_folder_never_queues_a_link_out_of_the_root() {
        let base = std::env::temp_dir().join(format!("av1c_add_escape_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let outside = base.join("outside");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.mkv"), b"x").unwrap();
        std::os::unix::fs::symlink(outside.join("secret.mkv"), root.join("link.mkv")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.mkv"), root.join("sub/link.mkv")).unwrap();

        let mut config = AppConfig::default();
        config.daemon.browse_root = root.to_string_lossy().into_owned();
        let shared: SharedState = Arc::new(Mutex::new(DaemonState::new(config)));
        let (probe_tx, _probe_rx) = mpsc::channel();
        let shutdown = AtomicBool::new(false);

        for mode in ["folder", "folder_recursive"] {
            let (code, body) = queue_add(
                &shared,
                &probe_tx,
                &json!({"path": root.to_string_lossy(), "mode": mode}),
                &shutdown,
            );
            assert_eq!(
                (code, &body["error"]),
                (
                    400,
                    &json!(crate::i18n::t(
                        crate::i18n::Language::English,
                        Msg::NoVideoFiles
                    ))
                ),
                "{mode} queued something"
            );
            assert!(lock(&shared).queue.state.jobs.is_empty());
        }

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn clearing_finished_files_needs_no_confirmation() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(PathBuf::from("/x/in.mkv"));
        job.status = JobStatus::DoneWithVmaf { score: 96.0 };
        state.queue.push(job);
        let shared = Arc::new(Mutex::new(state));

        let (code, body) = queue_clear_finished(&shared, &serde_json::json!({}));
        assert_eq!(code, 200);
        assert_eq!(body["removed"], 1);
    }

    #[test]
    fn the_snapshot_carries_crf_and_source_retention() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(PathBuf::from("/x/in.mkv"));
        job.status = JobStatus::DoneWithVmaf { score: 96.0 };
        job.crf = Some(30);
        job.source_kept_vmaf = Some(91.0);
        job.output_path = Some(PathBuf::from("/x/out.mkv"));
        state.queue.push(job);
        let shared = Arc::new(Mutex::new(state));

        let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
        let (queue, _) = parse_snapshot(body).expect("a snapshot").queue_state();
        let job = &queue.jobs[0];
        assert_eq!(job.crf, Some(30));
        assert_eq!(job.source_kept_vmaf, Some(91.0));
        assert_eq!(job.output_path, Some(PathBuf::from("/x/out.mkv")));
    }

    /// The snapshot carries the exact session counters: `count_cancelled`
    /// counts a job as skipped and cancelled, and the display subtracts.
    #[test]
    fn the_snapshot_carries_exact_cancellation_counts() {
        let mut state = DaemonState::new(AppConfig::default());
        state.queue.state.skipped_count = 1;
        state.queue.state.count_cancelled(1);
        let shared = Arc::new(Mutex::new(state));

        let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
        let (queue, _) = parse_snapshot(body).expect("a snapshot").queue_state();
        assert_eq!(queue.cancelled_count, 1);
        assert_eq!(queue.skipped_count, 2);
    }

    /// Tracks close once the job sits in the running session.
    #[test]
    fn tracks_close_once_their_job_is_in_the_running_session() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut started = EncodingJob::new(PathBuf::from("/tmp/started.mkv"));
        started.status = JobStatus::Ready;
        let started_id = state.queue.push(started);
        let mut waiting = EncodingJob::new(PathBuf::from("/tmp/waiting.mkv"));
        waiting.status = JobStatus::Ready;
        let waiting_id = state.queue.push(waiting);
        state.session = Some(EncodeSession {
            job_ids: vec![started_id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;

        assert!(!tracks_editable(
            &state,
            started_id,
            &state.queue.state.jobs[0]
        ));
        assert!(tracks_editable(
            &state,
            waiting_id,
            &state.queue.state.jobs[1]
        ));
    }

    #[test]
    fn a_waiting_session_job_can_be_removed() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut active = EncodingJob::new(PathBuf::from("/tmp/active.mkv"));
        active.status = JobStatus::Encoding { progress: 10.0 };
        let active_id = state.queue.push(active);
        let mut waiting = EncodingJob::new(PathBuf::from("/tmp/waiting.mkv"));
        waiting.status = JobStatus::Ready;
        let waiting_id = state.queue.push(waiting);
        state.session = Some(EncodeSession {
            job_ids: vec![active_id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;
        state.queue.state.total_jobs_to_encode = 2;
        let shared = Arc::new(Mutex::new(state));

        let (code, body) = queue_remove(&shared, &serde_json::json!({"id": waiting_id}));

        assert_eq!((code, body), (200, serde_json::json!({"ok": true})));
        let state = lock(&shared);
        assert!(state.queue.job_by_id(waiting_id).is_none());
        assert_eq!(state.queue.state.total_jobs_to_encode, 1);
        drop(state);

        let (code, body) = queue_remove(&shared, &serde_json::json!({"id": active_id}));
        assert_eq!(code, 409);
        assert_eq!(
            body["error"],
            crate::i18n::t(
                crate::i18n::Language::English,
                crate::i18n::Msg::ErrJobEncoding
            )
        );
    }

    #[test]
    fn cancelling_an_encode_also_settles_ready_jobs() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut active = EncodingJob::new(PathBuf::from("active.mkv"));
        active.status = JobStatus::Encoding { progress: 10.0 };
        let active_id = state.queue.push(active);
        let mut waiting = EncodingJob::new(PathBuf::from("waiting.mkv"));
        waiting.status = JobStatus::Ready;
        let waiting_id = state.queue.push(waiting);
        let cancelled = Arc::new(AtomicBool::new(false));
        state.session = Some(EncodeSession {
            job_ids: vec![active_id],
            cancel_flag: cancelled.clone(),
        });
        state.encoding_active = true;
        let rip = Arc::new(AtomicBool::new(false));
        state.disc.active = true;
        state.disc.cancel_flag = Some(rip.clone());
        let shared = Arc::new(Mutex::new(state));

        queue_cancel(&shared);

        let state = lock(&shared);
        assert!(!rip.load(std::sync::atomic::Ordering::Acquire));
        assert!(
            !state
                .analysis_cancel
                .load(std::sync::atomic::Ordering::Acquire)
        );
        assert!(cancelled.load(std::sync::atomic::Ordering::Relaxed));
        assert!(matches!(
            state.queue.job_by_id(waiting_id).unwrap().status,
            JobStatus::Skipped { .. }
        ));
        assert_eq!(state.queue.state.skipped_count, 1);
        assert_eq!(state.queue.state.cancelled_count, 1);
    }

    #[test]
    fn a_ready_job_moves_up_with_its_stable_id() {
        let mut state = DaemonState::new(AppConfig::default());
        for name in ["first.mkv", "second.mkv"] {
            let mut job = EncodingJob::new(PathBuf::from(name));
            job.status = JobStatus::Ready;
            state.queue.push(job);
        }
        let shared = Arc::new(Mutex::new(state));

        let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
        let (_, ids) = parse_snapshot(body).expect("a snapshot").queue_state();
        let second_id = ids[1];
        assert!(lock(&shared).queue.state.can_move_ready_up(1));

        assert_eq!(
            queue_move_up(&shared, &serde_json::json!({"id": second_id})),
            (200, serde_json::json!({"moved": true}))
        );

        let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
        let (queue, ids) = parse_snapshot(body).expect("a snapshot").queue_state();
        assert_eq!(ids[0], second_id);
        assert_eq!(queue.jobs[0].filename(), "second.mkv");
        assert!(!queue.can_move_ready_up(0));
    }

    /// An empty root allows everything; a configured one confines to itself.
    #[test]
    fn browse_root_confines_paths() {
        let dir = std::env::temp_dir();
        let root = dir.join(format!("av1c_root_test_{}", std::process::id()));
        let inside = root.join("inside");
        std::fs::create_dir_all(&inside).unwrap();

        let root_str = root.to_string_lossy().into_owned();
        assert!(within_root(&inside, &root_str));
        assert!(within_root(&root, &root_str));
        assert!(within_root(&inside, ""));

        // Traversal is resolved before the comparison.
        assert!(!within_root(&dir, &root_str));
        assert!(!within_root(&root.join("..").join(".."), &root_str));

        #[cfg(unix)]
        {
            let outside = dir.join(format!("av1c_outside_{}", std::process::id()));
            std::fs::write(&outside, b"x").unwrap();
            let link = root.join("outside.mkv");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            assert!(!within_root(&link, &root_str));
            let _ = std::fs::remove_file(outside);
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    /// A path that cannot be resolved is refused.
    #[test]
    fn unresolvable_paths_are_refused_under_a_root() {
        let root = std::env::temp_dir().join(format!("av1c_unresolvable_{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let root_str = root.to_string_lossy().into_owned();
        assert!(!within_root(&root.join("gone/x.mkv"), &root_str));
        // The root itself resolves, so the refusal is about the missing path.
        assert!(within_root(&root, &root_str));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn queued_paths_keep_the_resolved_target_that_passed_confinement() {
        let base = std::env::temp_dir().join(format!("av1c_queue_link_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let source = base.join("movie.mkv");
        let link = base.join("alias.mkv");
        std::fs::write(&source, b"video").unwrap();
        std::os::unix::fs::symlink(&source, &link).unwrap();

        let config = AppConfig {
            daemon: DaemonConfig {
                browse_root: base.to_string_lossy().into_owned(),
                ..DaemonConfig::default()
            },
            ..AppConfig::default()
        };
        let shared = Arc::new(Mutex::new(DaemonState::new(config)));
        let (tx, rx) = std::sync::mpsc::channel();
        let (status, _) = queue_add(
            &shared,
            &tx,
            &serde_json::json!({"path": link, "mode": "file"}),
            &std::sync::atomic::AtomicBool::new(false),
        );

        assert_eq!(status, 200);
        assert_eq!(
            lock(&shared).queue.state.jobs[0].path,
            source.canonicalize().unwrap()
        );
        assert_eq!(
            std::path::PathBuf::from(rx.recv().unwrap().1),
            source.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(base);
    }

    fn dry_run_fixture(name: &str) -> (PathBuf, SharedState) {
        let base = std::env::temp_dir().join(format!("{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        for file in ["b.mp4", "a.mkv", "notes.txt"] {
            std::fs::write(base.join(file), b"x").unwrap();
        }
        let base = base.canonicalize().unwrap();
        let config = AppConfig {
            daemon: DaemonConfig {
                browse_root: base.to_string_lossy().into_owned(),
                ..DaemonConfig::default()
            },
            ..AppConfig::default()
        };
        (base, Arc::new(Mutex::new(DaemonState::new(config))))
    }

    #[test]
    fn a_dry_run_lists_the_folder_and_queues_nothing() {
        let (base, shared) = dry_run_fixture("av1c_dry_list");
        let (tx, rx) = mpsc::channel();
        let (code, body) = queue_add(
            &shared,
            &tx,
            &json!({"path": base, "mode": "folder", "dry_run": true}),
            &AtomicBool::new(false),
        );
        assert_eq!(code, 200);
        assert_eq!(
            body,
            json!({"files": [
                base.join("a.mkv").to_string_lossy(),
                base.join("b.mp4").to_string_lossy(),
            ]})
        );
        assert!(lock(&shared).queue.state.jobs.is_empty());
        assert!(matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_dry_run_lists_what_a_real_add_queues() {
        let (base, shared) = dry_run_fixture("av1c_dry_real");
        let (tx, _rx) = mpsc::channel();
        let shutdown = AtomicBool::new(false);
        let (_, dry) = queue_add(
            &shared,
            &tx,
            &json!({"path": base, "mode": "folder", "dry_run": true}),
            &shutdown,
        );
        let (code, _) = queue_add(
            &shared,
            &tx,
            &json!({"path": base, "mode": "folder"}),
            &shutdown,
        );
        assert_eq!(code, 200);
        let queued: Vec<Value> = lock(&shared)
            .queue
            .state
            .jobs
            .iter()
            .map(|j| json!(j.path.to_string_lossy()))
            .collect();
        assert_eq!(dry["files"], json!(queued));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_dry_run_outside_browse_root_is_refused() {
        let (base, shared) = dry_run_fixture("av1c_dry_outside");
        let outside = std::env::temp_dir();
        let (tx, _rx) = mpsc::channel();
        let (code, _) = queue_add(
            &shared,
            &tx,
            &json!({"path": outside, "mode": "folder", "dry_run": true}),
            &AtomicBool::new(false),
        );
        assert_eq!(code, 403);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn two_recursive_dry_runs_in_a_row_both_answer() {
        let (base, shared) = dry_run_fixture("av1c_dry_twice");
        let (tx, _rx) = mpsc::channel();
        let shutdown = AtomicBool::new(false);
        let body = json!({"path": base, "mode": "folder_recursive", "dry_run": true});
        let (first, _) = queue_add(&shared, &tx, &body, &shutdown);
        let (second, files) = queue_add(&shared, &tx, &body, &shutdown);
        assert_eq!((first, second), (200, 200));
        assert_eq!(files["files"].as_array().map(Vec::len), Some(2));
        assert!(!lock(&shared).recursive_scan_active);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_non_boolean_dry_run_is_rejected() {
        let (base, shared) = dry_run_fixture("av1c_dry_bad");
        let (tx, rx) = mpsc::channel();
        let (code, _) = queue_add(
            &shared,
            &tx,
            &json!({"path": base, "mode": "folder", "dry_run": "yes"}),
            &AtomicBool::new(false),
        );
        assert_eq!(code, 400);
        assert!(lock(&shared).queue.state.jobs.is_empty());
        assert!(matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)));
        let _ = std::fs::remove_dir_all(&base);
    }

    mod discs {
        use super::super::*;
        use crate::daemon::state::DaemonState;
        use crate::disc::{DiscDrive, DiscTitle};
        use std::sync::{Arc, Mutex, mpsc};
        use std::time::Duration;

        /// A daemon that has listed one drive and scanned it, as a client must
        /// have done before it can ask for anything else.
        fn scanned(output_directory: Option<String>) -> SharedState {
            let config = AppConfig {
                output: crate::config::OutputConfig {
                    output_directory,
                    ..crate::config::OutputConfig::default()
                },
                ..AppConfig::default()
            };
            let shared: SharedState = Arc::new(Mutex::new(DaemonState::new(config)));
            {
                let mut state = lock(&shared);
                state.disc.drives = vec![DiscDrive {
                    id: 0,
                    name: "BD-RE".to_string(),
                    disc_label: Some("DISC".to_string()),
                }];
                state.disc.scanned_source =
                    Some(crate::disc::DiscSource::Drive(state.disc.drives[0].clone()));
                state.disc.titles = vec![DiscTitle {
                    id: 3,
                    name: "Feature".to_string(),
                    duration: Duration::from_mins(90),
                    size_bytes: 1024,
                    chapters: 12,
                    tracks: vec!["Video AVC 1920x1080".to_string()],
                }];
            }
            shared
        }

        fn rip(shared: &SharedState, body: &Value) -> (u16, Value) {
            let (tx, _rx) = mpsc::channel();
            discs_rip(shared, &tx, body)
        }

        /// Ids the server never handed out are refused before `MakeMKV` is
        /// ever consulted.
        #[test]
        fn only_ids_the_server_issued_are_accepted() {
            let shared = scanned(Some("/tmp".to_string()));
            let (tx, _rx) = mpsc::channel();

            // Each case names its own refusal; a missing makemkvcon also
            // answers 400.
            for (body, error) in [
                (json!({"drive": 7}), "unknown drive id"),
                (json!({}), "missing or invalid 'drive'"),
                (json!({"drive": -1}), "missing or invalid 'drive'"),
            ] {
                assert_eq!(
                    discs_scan(&shared, &tx, &body),
                    (400, json!({"error": error}))
                );
            }

            for (body, error) in [
                (
                    json!({"drive": 7, "titles": [3]}),
                    crate::i18n::t(crate::i18n::Language::English, Msg::ErrScanDiscFirst),
                ),
                (json!({"drive": 0, "titles": [9]}), "unknown title id 9"),
                (
                    json!({"drive": 0, "titles": []}),
                    "'titles' must be a non-empty list of ids",
                ),
                (
                    json!({"drive": 0, "titles": [3, 3]}),
                    "title id 3 is listed twice",
                ),
                (
                    json!({"drive": 0, "titles": ["../../etc"]}),
                    "'titles' must be a non-empty list of ids",
                ),
            ] {
                assert_eq!(rip(&shared, &body), (400, json!({"error": error})));
            }
            // Nothing was started, and no job was queued on the way out.
            assert!(!lock(&shared).disc.active);
            assert!(lock(&shared).queue.state.jobs.is_empty());
        }

        /// One drive, one run.
        #[test]
        fn a_second_run_is_refused_while_one_is_active() {
            let shared = scanned(Some("/tmp".to_string()));
            lock(&shared).disc.active = true;
            let (tx, _rx) = mpsc::channel();

            assert_eq!(discs_list(&shared).0, 409);
            assert_eq!(discs_scan(&shared, &tx, &json!({"drive": 0})).0, 409);
            assert_eq!(rip(&shared, &json!({"drive": 0, "titles": [3]})).0, 409);
        }

        /// Without a configured destination directory, the rip never starts.
        #[test]
        fn a_rip_without_a_destination_is_refused_with_the_reason() {
            let shared = scanned(None);
            let (status, body) = rip(&shared, &json!({"drive": 0, "titles": [3]}));
            assert_eq!(status, 400);
            assert_eq!(
                body["error"],
                json!(
                    crate::disc::DiscError::NoDestination.message(crate::i18n::Language::English)
                )
            );
            assert!(lock(&shared).queue.state.jobs.is_empty());
        }

        /// A disc folder is read through the same boundary as the file
        /// browser: a client cannot reach one outside the browse root.
        #[cfg(unix)]
        #[test]
        fn a_folder_outside_the_browse_root_is_refused() {
            use crate::disc::testing::{Fake, fake_makemkvcon};

            let root =
                std::env::temp_dir().join(format!("av1c_api_disc_root_{}", std::process::id()));
            let outside =
                std::env::temp_dir().join(format!("av1c_api_disc_outside_{}", std::process::id()));
            for dir in [&root, &outside] {
                let _ = std::fs::remove_dir_all(dir);
            }
            std::fs::create_dir_all(root.join("THE_DISC/BDMV")).unwrap();
            std::fs::create_dir_all(outside.join("THE_DISC/BDMV")).unwrap();

            let shared = scanned(Some("/tmp".to_string()));
            {
                let mut state = lock(&shared);
                state.config.daemon.browse_root = root.to_string_lossy().into_owned();
                let bin = fake_makemkvcon(&outside.join("bin"), &Fake::FolderScan);
                state.config.disc.makemkvcon_path = Some(bin.to_string_lossy().into_owned());
            }
            let (tx, _rx) = mpsc::channel();

            let (status, body) = discs_scan(
                &shared,
                &tx,
                &json!({"folder": outside.join("THE_DISC").to_string_lossy()}),
            );
            assert_eq!(status, 403);
            assert!(
                body["error"].as_str().unwrap().contains("browse root"),
                "{body}"
            );
            assert!(!lock(&shared).disc.active, "nothing was started");

            // The same folder under the root is scanned, and the scan records
            // the source the titles will belong to.
            let inside = root.join("THE_DISC");
            let (status, _) =
                discs_scan(&shared, &tx, &json!({"folder": inside.to_string_lossy()}));
            assert_eq!(status, 200);
            let state = lock(&shared);
            assert!(state.disc.active);
            assert_eq!(
                state.disc.scanned_source,
                Some(crate::disc::DiscSource::folder(inside.canonicalize().unwrap()).unwrap())
            );
            drop(state);

            for dir in [&root, &outside] {
                let _ = std::fs::remove_dir_all(dir);
            }
        }

        /// Once shutdown starts, neither a scan nor a rip claims the drive.
        #[cfg(unix)]
        #[test]
        fn no_disc_run_starts_once_shutdown_begins() {
            use crate::disc::testing::{Fake, fake_makemkvcon};

            let dir =
                std::env::temp_dir().join(format!("av1c_api_disc_shutdown_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let shared = scanned(Some("/tmp".to_string()));
            {
                let mut state = lock(&shared);
                let bin = fake_makemkvcon(&dir.join("bin"), &Fake::FolderScan);
                state.config.disc.makemkvcon_path = Some(bin.to_string_lossy().into_owned());
                state
                    .shutting_down
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            let (tx, _rx) = mpsc::channel();

            assert_eq!(discs_scan(&shared, &tx, &json!({"drive": 0})).0, 503);
            assert_eq!(rip(&shared, &json!({"drive": 0, "titles": [3]})).0, 503);
            let state = lock(&shared);
            assert!(!state.disc.active);
            assert!(state.queue.state.jobs.is_empty());
            drop(state);
            let _ = std::fs::remove_dir_all(dir);
        }

        /// The scan stores the canonical folder path; a rip request may spell
        /// the same folder through a symlink.
        #[cfg(unix)]
        #[test]
        fn a_symlinked_folder_rips_after_its_scan() {
            use crate::disc::testing::{Fake, fake_makemkvcon};

            let root =
                std::env::temp_dir().join(format!("av1c_api_disc_link_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("THE_DISC/BDMV")).unwrap();
            std::fs::create_dir_all(root.join("out")).unwrap();
            std::os::unix::fs::symlink(root.join("THE_DISC"), root.join("LINK")).unwrap();

            let shared = scanned(Some("/tmp".to_string()));
            {
                let mut state = lock(&shared);
                let bin = fake_makemkvcon(&root.join("bin"), &Fake::Rip);
                state.config.disc.makemkvcon_path = Some(bin.to_string_lossy().into_owned());
                state.config.output.output_directory =
                    Some(root.join("out").to_string_lossy().into_owned());
                state.config.disc.staging_directory =
                    Some(root.join("staging").to_string_lossy().into_owned());
                state.config.daemon.browse_root = root.to_string_lossy().into_owned();
                state.disc.scanned_source = Some(
                    crate::disc::DiscSource::folder(root.join("THE_DISC").canonicalize().unwrap())
                        .unwrap(),
                );
            }

            let (status, body) = rip(
                &shared,
                &json!({"folder": root.join("LINK").to_string_lossy(), "titles": [3]}),
            );
            assert_eq!((status, &body), (200, &json!({"ok": true, "jobs": [1]})));
            assert!(lock(&shared).disc.active);
            lock(&shared)
                .disc
                .cancel_flag
                .as_ref()
                .unwrap()
                .store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(worker) = lock(&shared).disc_worker.take() {
                let _ = worker.join();
            }
            let _ = std::fs::remove_dir_all(&root);
        }

        /// A rip must be preceded by a scan of that same drive.
        #[test]
        fn ripping_an_unscanned_drive_is_refused() {
            let shared = scanned(Some("/tmp".to_string()));
            lock(&shared).disc.scanned_source = None;
            assert_eq!(rip(&shared, &json!({"drive": 0, "titles": [3]})).0, 400);
        }

        /// The snapshot carries disc state; there is no second poll.
        #[test]
        fn the_snapshot_carries_the_disc_block() {
            let shared = scanned(Some("/tmp".to_string()));
            let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
            let snapshot = crate::daemon::client::parse_snapshot(body).expect("a snapshot");
            assert!(!snapshot.disc.active);
            assert_eq!(snapshot.disc.titles[0].id, 3);
            assert_eq!(snapshot.disc.titles[0].chapters, 12);
            assert_eq!(snapshot.disc.error, None);
        }

        /// A drive listing keeps its own flag in the snapshot; `active` alone
        /// does not say a rip is actionable.
        #[test]
        fn a_drive_listing_is_reported_as_a_listing() {
            let shared = scanned(Some("/tmp".to_string()));
            {
                let mut state = lock(&shared);
                state.disc.active = true;
                state.disc.listing = true;
            }
            let body = snapshot_wait(&shared, None, Duration::ZERO, Duration::ZERO);
            let snapshot = crate::daemon::client::parse_snapshot(body).expect("a snapshot");
            assert!(snapshot.disc.active);
            assert!(snapshot.disc.listing);
        }

        /// The error and titles from the last run are dropped when a new
        /// dialog lists the drives.
        #[test]
        fn a_drive_listing_clears_the_last_error() {
            let shared = scanned(Some("/tmp".to_string()));
            {
                let mut state = lock(&shared);
                state.disc.error = Some("old failure".to_string());
                state.disc.disc_type = Some("Blu-ray disc".to_string());
                state.config.disc.makemkvcon_path = Some("/nonexistent/makemkvcon".to_string());
            }
            discs_list(&shared);
            let state = lock(&shared);
            assert_eq!(state.disc.error, None);
            assert_eq!(state.disc.titles, Vec::<crate::disc::DiscTitle>::new());
            assert_eq!(state.disc.disc_type, None);
            assert_eq!(state.disc.scanned_source, None);
            assert!(!state.disc.active);
        }

        /// Cancelling raises the flag the run is watching.
        #[test]
        fn cancelling_reaches_the_running_worker() {
            let shared = scanned(Some("/tmp".to_string()));
            let flag = Arc::new(AtomicBool::new(false));
            {
                let mut state = lock(&shared);
                state.disc.active = true;
                state.disc.cancel_flag = Some(flag.clone());
            }
            assert_eq!(discs_cancel(&shared).0, 200);
            assert!(flag.load(std::sync::atomic::Ordering::Relaxed));
            // The run stays active until its own event says it stopped.
            assert!(lock(&shared).disc.active);
        }
    }

    mod settings {
        use super::super::*;
        use crate::config::{DaemonConfig, DiscConfig};
        use crate::daemon::state::DaemonState;
        use std::sync::Mutex;

        fn guarded() -> DaemonConfig {
            DaemonConfig {
                auth_token: "s3cret".repeat(6),
                browse_root: "/media".to_string(),
                ..DaemonConfig::default()
            }
        }

        /// The live config a POST is merged onto.
        fn live() -> AppConfig {
            AppConfig {
                daemon: guarded(),
                disc: DiscConfig {
                    makemkvcon_path: Some("/opt/makemkvcon".to_string()),
                    ..DiscConfig::default()
                },
                ..AppConfig::default()
            }
        }

        /// The auth token is never included in a config response.
        #[test]
        fn the_auth_token_is_never_served() {
            let config = AppConfig {
                daemon: guarded(),
                ..AppConfig::default()
            };
            let value = redacted(&config);
            assert_eq!(value["daemon"]["auth_token"], json!(""));
            // Everything else is still reported as it stands.
            assert_eq!(value["daemon"]["browse_root"], json!("/media"));
        }

        /// A client cannot change `browse_root`, `auth_token`, or the path of
        /// the binary the server executes.
        #[test]
        fn the_daemon_block_survives_a_hostile_post() {
            let mut hostile = serde_json::to_value(AppConfig::default()).unwrap();
            hostile["daemon"]["browse_root"] = json!("");
            hostile["daemon"]["auth_token"] = json!("");
            hostile["daemon"]["bind_address"] = json!("0.0.0.0");
            hostile["disc"]["makemkvcon_path"] = json!("/tmp/evil.sh");

            let merged = merged_settings(&hostile, &live(), false).unwrap();
            assert_eq!(merged.daemon, guarded());
            assert_eq!(merged.disc, live().disc);
        }

        /// A save that moves the bind address back to loopback cannot clear
        /// `browse_root` while the running server still listens publicly.
        #[test]
        fn browse_root_cannot_be_cleared_while_bound_publicly() {
            let root = std::env::temp_dir().join(format!("av1c_bound_root_{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            let live = AppConfig {
                daemon: DaemonConfig {
                    bind_address: "0.0.0.0".to_string(),
                    allow_insecure_lan: true,
                    browse_root: root.to_string_lossy().into_owned(),
                    ..DaemonConfig::default()
                },
                ..AppConfig::default()
            };
            let shared = Arc::new(Mutex::new(DaemonState::new(live.clone())));
            let mut body = serde_json::to_value(&live).unwrap();
            body["daemon"]["bind_address"] = json!("127.0.0.1");
            body["daemon"]["browse_root"] = json!("");

            assert_eq!(settings_post(&shared, &body, true).0, 400);
            assert_eq!(
                lock(&shared).config.daemon.browse_root,
                live.daemon.browse_root
            );
            let _ = std::fs::remove_dir_all(root);
        }

        /// Ordinary settings still apply, and are still sanitized on the way in.
        #[test]
        fn non_daemon_settings_still_apply() {
            let mut body = serde_json::to_value(AppConfig::default()).unwrap();
            body["output"]["suffix"] = json!("../escape");

            let merged = merged_settings(&body, &AppConfig::default(), false).unwrap();
            assert_eq!(merged.output.suffix, "..escape");
        }

        #[test]
        fn out_of_range_numbers_are_rejected_instead_of_silently_clamped() {
            let mut body = serde_json::to_value(AppConfig::default()).unwrap();
            body["audio"]["opus_bitrate_per_channel"] = json!(9000);
            assert!(merged_settings(&body, &AppConfig::default(), false).is_err());
        }

        #[test]
        fn invalid_nvenc_preset_is_rejected() {
            let mut body = serde_json::to_value(AppConfig::default()).unwrap();
            body["performance"]["nvenc_preset"] = json!("slowest");
            assert!(merged_settings(&body, &AppConfig::default(), false).is_err());
        }

        /// Under a browse root, a missing directory outside it and an existing
        /// one outside it are refused with the same message.
        #[test]
        fn an_outside_output_directory_does_not_reveal_whether_it_exists() {
            let base =
                std::env::temp_dir().join(format!("av1c_settings_probe_{}", std::process::id()));
            let root = base.join("root");
            let outside = base.join("outside");
            std::fs::create_dir_all(&root).unwrap();
            std::fs::create_dir_all(&outside).unwrap();
            let live = AppConfig {
                daemon: DaemonConfig {
                    browse_root: root.to_string_lossy().into_owned(),
                    ..DaemonConfig::default()
                },
                ..AppConfig::default()
            };
            let refusal = |directory: &Path| {
                let mut body = serde_json::to_value(&live).unwrap();
                body["output"]["same_directory"] = json!(false);
                body["output"]["output_directory"] = json!(directory);
                merged_settings(&body, &live, false).unwrap_err()
            };
            let expected =
                crate::i18n::t(live.language, Msg::OutputDirectoryOutsideBrowseRoot).to_string();
            assert_eq!(refusal(&outside), expected);
            assert_eq!(refusal(&base.join("missing")), expected);
            assert_eq!(refusal(&root.join("missing")), expected);
            let _ = std::fs::remove_dir_all(base);
        }

        #[test]
        fn output_directory_cannot_escape_browse_root() {
            let base =
                std::env::temp_dir().join(format!("av1c_settings_root_{}", std::process::id()));
            let root = base.join("root");
            let inside = root.join("output");
            let outside = base.join("outside");
            std::fs::create_dir_all(&inside).unwrap();
            std::fs::create_dir_all(&outside).unwrap();
            let daemon = DaemonConfig {
                browse_root: root.to_string_lossy().into_owned(),
                ..DaemonConfig::default()
            };
            let mut body = serde_json::to_value(AppConfig::default()).unwrap();
            body["output"]["same_directory"] = json!(false);
            body["output"]["output_directory"] = json!(outside);
            assert!(
                merged_settings(
                    &body,
                    &AppConfig {
                        daemon: daemon.clone(),
                        ..AppConfig::default()
                    },
                    false,
                )
                .is_err()
            );

            // Ripped files use the output directory even when outputs sit
            // next to their sources.
            body["output"]["same_directory"] = json!(true);
            assert!(
                merged_settings(
                    &body,
                    &AppConfig {
                        daemon: daemon.clone(),
                        ..AppConfig::default()
                    },
                    false,
                )
                .is_err()
            );
            body["output"]["same_directory"] = json!(false);

            body["output"]["output_directory"] = json!(inside);
            let merged = merged_settings(
                &body,
                &AppConfig {
                    daemon: daemon.clone(),
                    ..AppConfig::default()
                },
                false,
            )
            .unwrap();
            assert_eq!(
                merged.output.output_directory,
                Some(
                    inside
                        .canonicalize()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                )
            );
            let _ = std::fs::remove_dir_all(base);
        }

        /// A finished job whose source is gone does not block a browse-root change.
        #[test]
        fn finished_jobs_do_not_block_a_browse_root_change() {
            use crate::daemon::state::DaemonState;
            use std::sync::{Arc, Mutex};

            let base =
                std::env::temp_dir().join(format!("av1c_settings_done_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            let old_root = base.join("old");
            let new_root = base.join("new");
            let output_dir = new_root.join("out");
            std::fs::create_dir_all(&old_root).unwrap();
            std::fs::create_dir_all(&output_dir).unwrap();

            let live = AppConfig {
                daemon: DaemonConfig {
                    browse_root: old_root.to_string_lossy().into_owned(),
                    ..DaemonConfig::default()
                },
                ..AppConfig::default()
            };
            let shared = Arc::new(Mutex::new(DaemonState::new(live.clone())));
            let mut job = EncodingJob::new(old_root.join("gone.mkv"));
            job.output_path = Some(old_root.join("gone.av1.mkv"));
            job.status = JobStatus::Done;
            lock(&shared).queue.push(job);

            let mut body = serde_json::to_value(&live).unwrap();
            body["daemon"]["browse_root"] = json!(new_root);
            body["output"]["same_directory"] = json!(false);
            body["output"]["output_directory"] = json!(output_dir);

            let (code, response) = settings_post(&shared, &body, true);
            assert_eq!(code, 200, "{response}");
            let _ = std::fs::remove_dir_all(base);
        }

        #[test]
        fn language_changes_preserve_host_settings() {
            let current = live();
            for local in [true, false] {
                for code in ["ja", "ru", "pt", "ar"] {
                    let merged =
                        merged_settings(&json!({"language": code}), &current, local).unwrap();
                    assert_eq!(serde_json::to_value(merged.language).unwrap(), json!(code));
                    assert_eq!(merged.daemon, current.daemon);
                    assert_eq!(merged.disc, current.disc);
                }
                assert!(merged_settings(&json!({"language": "xx"}), &current, local).is_err());
            }
        }

        /// A settings body naming only some keys keeps the live values for the
        /// rest; a present key of the wrong type is refused.
        #[test]
        fn a_partial_settings_body_keeps_the_live_values() {
            let mut current = live();
            current.output.suffix = "_small".to_string();
            current.quality.delete_source_on_success = true;
            current.quality_preset = crate::config::QualityPreset::Custom;
            current.presets.sd.crf = 30;

            let merged = merged_settings(
                &json!({"quality": {"vmaf_threshold": 95.0}}),
                &current,
                true,
            )
            .unwrap();
            assert!((merged.quality.vmaf_threshold - 95.0).abs() < f64::EPSILON);
            assert!(merged.quality.delete_source_on_success);
            assert_eq!(merged.output.suffix, "_small");
            assert_eq!(merged.presets.sd.crf, 30);
            assert_eq!(merged.daemon.auth_token, current.daemon.auth_token);

            assert!(
                merged_settings(
                    &json!({"quality": {"vmaf_threshold": "95"}}),
                    &current,
                    true
                )
                .is_err()
            );
            assert!(merged_settings(&json!({"output": {"suffix": 5}}), &current, true).is_err());
        }

        /// A refused save that restores the live settings answers 409; one
        /// that cannot write them back answers 500.
        #[test]
        fn a_failed_settings_restore_is_a_server_error() {
            let current = live();
            let path = AppConfig::config_path();
            let (code, body) = restore_live_settings(&current, "conflict");
            assert_eq!(code, 409, "{body}");
            assert_eq!(body["error"], "conflict");
            assert_eq!(AppConfig::load_existing(), current);

            std::fs::remove_file(&path).unwrap();
            std::fs::create_dir_all(path.join("blocker")).unwrap();
            let (code, body) = restore_live_settings(&current, "conflict");
            assert_eq!(code, 500, "{body}");
            assert!(
                body["error"]
                    .as_str()
                    .is_some_and(|e| e
                        .starts_with(crate::i18n::t(current.language, Msg::SettingsRestoreFailed))),
                "{body}"
            );
            std::fs::remove_dir_all(&path).unwrap();
        }

        #[test]
        fn output_directory_is_required_when_outputs_are_separate() {
            let mut body = serde_json::to_value(AppConfig::default()).unwrap();
            body["output"]["same_directory"] = json!(false);
            body["output"]["output_directory"] = Value::Null;
            assert!(merged_settings(&body, &AppConfig::default(), false).is_err());
        }

        /// A saved output directory that no longer exists does not block other
        /// changes and is reported back as a warning; a new directory must exist.
        #[test]
        fn an_unchanged_missing_output_directory_is_kept_with_a_warning() {
            use crate::daemon::state::DaemonState;
            use std::sync::{Arc, Mutex};

            let gone =
                std::env::temp_dir().join(format!("av1c_gone_output_{}", std::process::id()));
            let mut current = AppConfig::default();
            current.output.output_directory = Some(gone.to_string_lossy().into_owned());
            let mut body = serde_json::to_value(&current).unwrap();
            body["quality"]["vmaf_threshold"] = json!(91.0);

            let merged = merged_settings(&body, &current, false).unwrap();
            assert_eq!(
                merged.output.output_directory,
                current.output.output_directory
            );

            let shared = Arc::new(Mutex::new(DaemonState::new(current.clone())));
            let (code, response) = settings_post(&shared, &body, false);
            assert_eq!(code, 200, "{response}");
            assert!(response["_warning"].is_string(), "{response}");

            body["output"]["output_directory"] = json!(gone.join("other"));
            assert!(merged_settings(&body, &current, false).is_err());
        }

        #[test]
        fn a_save_warns_about_each_unusable_choice() {
            use crate::i18n::Language;

            let lang = Language::English;
            let folder = t(lang, Msg::OutputDirectoryMissing);
            let encoder = t(lang, Msg::EncoderUnavailable);
            assert_eq!(save_warning(lang, false, None), None);
            assert_eq!(save_warning(lang, false, Some(true)), None);
            assert_eq!(
                save_warning(lang, false, Some(false)).as_deref(),
                Some(encoder)
            );
            assert_eq!(save_warning(lang, true, None).as_deref(), Some(folder));
            assert_eq!(
                save_warning(lang, true, Some(false)),
                Some(format!("{folder} · {encoder}"))
            );
        }

        #[test]
        fn local_settings_can_update_guarded_fields_without_exposing_the_token() {
            let current = live();
            let mut body = serde_json::to_value(&current).unwrap();
            body["daemon"]["port"] = json!(9234);
            body["daemon"]["auth_token"] = json!("");
            let staging = std::env::temp_dir();
            body["disc"]["staging_directory"] = json!(staging);

            let merged = merged_settings(&body, &current, true).unwrap();

            assert_eq!(merged.daemon.port, 9234);
            assert_eq!(merged.daemon.auth_token, current.daemon.auth_token);
            assert_eq!(
                merged.disc.staging_directory,
                Some(
                    staging
                        .canonicalize()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                )
            );
        }

        /// Whitespace around a new browse root is trimmed before the path is
        /// resolved.
        #[test]
        fn a_padded_browse_root_is_accepted() {
            let current = live();
            let root = std::env::temp_dir();
            let mut body = serde_json::to_value(&current).unwrap();
            body["daemon"]["auth_token"] = json!("");
            body["daemon"]["browse_root"] = json!(format!("  {}  ", root.display()));

            let merged = merged_settings(&body, &current, true).unwrap();

            assert_eq!(
                merged.daemon.browse_root,
                root.canonicalize().unwrap().to_string_lossy()
            );
        }

        #[test]
        fn local_token_replacement_requires_a_strong_value() {
            let current = live();
            let mut body = serde_json::to_value(&current).unwrap();
            body["daemon"]["auth_token"] = json!("too-short");
            assert!(merged_settings(&body, &current, true).is_err());

            let replacement = "0123456789abcdef0123456789abcdef";
            body["daemon"]["auth_token"] = json!(replacement);
            let merged = merged_settings(&body, &current, true).unwrap();
            assert_eq!(merged.daemon.auth_token, replacement);
        }

        /// The staging directory cannot be moved while it holds queued
        /// rips.
        #[test]
        fn changing_the_staging_directory_is_refused_while_rips_are_queued() {
            let mut live = live();
            live.disc.staging_directory = Some("/scratch".to_string());
            let mut moved = live.clone();
            moved.disc.staging_directory = Some("/other".to_string());
            let inside = |_: &Path, _: &str| true;

            let rip = [(PathBuf::from("/scratch/rip-a1/DISC_t00.mkv"), None, true)];
            assert_eq!(
                crate::config::queue_conflict(&live, &moved, &rip, inside),
                Some(crate::i18n::t(
                    moved.language,
                    Msg::QueuedRipsPinStagingDirectory
                ))
            );
            let file = [(PathBuf::from("/media/movie.mkv"), None, false)];
            assert!(crate::config::queue_conflict(&live, &moved, &file, inside).is_none());
            assert!(crate::config::queue_conflict(&live, &live, &rip, inside).is_none());
        }

        /// The output directory cannot be cleared while ripped files wait to
        /// be encoded into it.
        #[test]
        fn clearing_the_output_directory_is_refused_while_rips_are_queued() {
            let mut live = live();
            live.output.output_directory = Some("/out".to_string());
            let mut cleared = live.clone();
            cleared.output.output_directory = None;
            let inside = |_: &Path, _: &str| true;

            let rip = [(PathBuf::from("/staging/rip-a1/DISC_t00.mkv"), None, true)];
            assert!(crate::config::queue_conflict(&live, &cleared, &rip, inside).is_some());
            let file = [(PathBuf::from("/media/movie.mkv"), None, false)];
            assert!(crate::config::queue_conflict(&live, &cleared, &file, inside).is_none());
            assert!(crate::config::queue_conflict(&live, &live, &rip, inside).is_none());
        }

        /// A job queued since the settings snapshot is checked against the
        /// new browse root by resolved-path prefix.
        #[test]
        fn a_job_queued_since_the_snapshot_blocks_a_browse_root_change() {
            let live = live();
            let mut config = live.clone();
            config.daemon.browse_root = "/new-root".to_string();
            let prefix = |path: &Path, root: &str| path.starts_with(root);

            let outside = [(PathBuf::from("/media/movie.mkv"), None, false)];
            assert!(crate::config::queue_conflict(&live, &config, &outside, prefix).is_some());
            let inside = [(PathBuf::from("/new-root/movie.mkv"), None, false)];
            assert!(crate::config::queue_conflict(&live, &config, &inside, prefix).is_none());
            // An unchanged root is never a conflict.
            assert!(crate::config::queue_conflict(&live, &live, &outside, prefix).is_none());
        }

        /// Paths confined against a browse root that has since changed are
        /// re-checked against the live one when they are queued.
        #[test]
        fn adding_rechecks_a_browse_root_changed_since_confinement() {
            use crate::daemon::state::DaemonState;
            use std::sync::{Arc, Mutex};

            let base = std::env::temp_dir().join(format!("av1c_add_root_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            std::fs::create_dir_all(base.join("root")).unwrap();
            let base = base.canonicalize().unwrap();
            let root = base.join("root");
            let outside = base.join("outside.mkv");
            let inside = root.join("inside.mkv");
            std::fs::write(&outside, b"video").unwrap();
            std::fs::write(&inside, b"video").unwrap();

            let config = AppConfig {
                daemon: DaemonConfig {
                    browse_root: root.to_string_lossy().into_owned(),
                    ..DaemonConfig::default()
                },
                ..AppConfig::default()
            };
            let shared = Arc::new(Mutex::new(DaemonState::new(config)));
            let (tx, _rx) = std::sync::mpsc::channel();

            crate::daemon::add_paths(&shared, &tx, vec![outside, inside.clone()], "");

            let state = lock(&shared);
            let queued: Vec<&PathBuf> = state.queue.state.jobs.iter().map(|j| &j.path).collect();
            assert_eq!(queued, [&inside]);
            drop(state);
            let _ = std::fs::remove_dir_all(base);
        }

        #[test]
        fn remote_clients_cannot_change_autostart() {
            let shared = Arc::new(std::sync::Mutex::new(
                crate::daemon::state::DaemonState::new(AppConfig::default()),
            ));
            let (status, _) = settings_service_post(&shared, &json!({"enabled": true}), false);
            assert_eq!(status, 403);
        }
    }

    #[test]
    fn only_one_recursive_scan_can_hold_the_server() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let first = RecursiveScanGuard::acquire(&shared).unwrap();
        assert!(RecursiveScanGuard::acquire(&shared).is_none());
        drop(first);
        assert!(RecursiveScanGuard::acquire(&shared).is_some());
    }

    mod tracks {
        use super::super::*;
        use crate::analyzer::VideoMetadata;
        use crate::daemon::state::DaemonState;
        use crate::queue::EncodingJob;
        use crate::tracks::AudioTrack;
        use std::sync::{Arc, Mutex};

        /// A queued job whose source carries Dolby Vision, on a chosen encoder.
        fn shared_with_dv_job(encoder: Encoder, dv_profile: Option<u8>) -> (SharedState, u64) {
            let mut state = DaemonState::new(AppConfig {
                encoder,
                ..AppConfig::default()
            });
            let mut job = EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
            job.metadata = Some(VideoMetadata {
                width: 3840,
                height: 2160,
                hdr_type: HdrType::DolbyVision,
                dv_profile,
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "hevc".to_string(),
                frame_rate_num: 24000,
                frame_rate_den: 1001,
                duration_secs: 60.0,
            });
            job.status = JobStatus::Ready;
            let id = state.queue.push(job);
            (Arc::new(Mutex::new(state)), id)
        }

        fn shared_with_job() -> (SharedState, u64) {
            let mut state = DaemonState::new(AppConfig::default());
            let mut job = EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
            job.audio_tracks = audio_tracks(3);
            job.status = JobStatus::Ready;
            let id = state.queue.push(job);
            (Arc::new(Mutex::new(state)), id)
        }

        fn audio_tracks(count: usize) -> Vec<AudioTrack> {
            (0..count)
                .map(|index| AudioTrack {
                    index,
                    language: None,
                    codec: "dts".to_string(),
                    channels: Some(6),
                    channel_layout: Some("5.1(side)".to_string()),
                    title: None,
                    bitrate: None,
                    sample_rate: None,
                })
                .collect()
        }

        /// The track view reports what a `WebM` output forces: Opus for other
        /// audio codecs and no bitmap subtitles, while a remux keeps the source
        /// container.
        /// Opus indices are kept a subset of the selected tracks.
        #[test]
        fn opus_indices_are_confined_to_selected_tracks() {
            let (shared, id) = shared_with_job();

            let (code, body) = job_tracks_set(
                &shared,
                &json!({"id": id, "audio_indices": [0, 2], "audio_to_opus": [1, 2]}),
            );
            assert_eq!(code, 200);
            assert_eq!(body["audio_to_opus"], json!([2]));
            let state = lock(&shared);
            let selection = &state.queue.job_by_id(id).unwrap().track_selection;
            assert_eq!(selection.audio_indices, vec![0, 2]);
            assert_eq!(selection.audio_to_opus, vec![2]);
        }

        /// Indices the file does not have are rejected rather than stored.
        #[test]
        fn unknown_track_indices_are_rejected() {
            let (shared, id) = shared_with_job();
            let before = lock(&shared)
                .queue
                .job_by_id(id)
                .unwrap()
                .track_selection
                .clone();

            let (code, body) = job_tracks_set(
                &shared,
                &json!({"id": id, "audio_indices": [0, 99], "audio_to_opus": [99]}),
            );
            assert_eq!(code, 400);
            assert!(
                body["error"]
                    .as_str()
                    .is_some_and(|e| e.contains("unknown track index")),
                "{body}"
            );
            let state = lock(&shared);
            let after = &state.queue.job_by_id(id).unwrap().track_selection;
            assert_eq!(after.audio_indices, before.audio_indices);
            assert!(!after.audio_indices.contains(&99));
        }

        /// A present key with the wrong type is refused and leaves the job as
        /// it was.
        #[test]
        fn a_track_field_of_the_wrong_type_is_refused() {
            let (shared, id) = shared_with_job();
            let before = lock(&shared).queue.job_by_id(id).unwrap().clone();

            for bad in [
                json!({"id": id, "audio_indices": "0"}),
                json!({"id": id, "subtitle_indices": {"0": true}}),
                json!({"id": id, "remux_only": "true"}),
                json!({"id": id, "audio_indices": [], "apply_to_remaining": 1}),
            ] {
                let (code, body) = job_tracks_set(&shared, &bad);
                assert_eq!(code, 400, "{bad} -> {body}");
            }
            let state = lock(&shared);
            let after = state.queue.job_by_id(id).unwrap();
            assert_eq!(
                after.track_selection.audio_indices,
                before.track_selection.audio_indices
            );
            assert_eq!(after.remux_only, before.remux_only);
        }

        #[test]
        fn saving_tracks_releases_job_for_encoding() {
            let (shared, id) = shared_with_job();
            lock(&shared).queue.job_by_id_mut(id).unwrap().status = JobStatus::AwaitingConfig;

            let (code, _) = job_tracks_set(&shared, &json!({"id": id}));

            assert_eq!(code, 200);
            assert!(matches!(
                lock(&shared).queue.job_by_id(id).unwrap().status,
                JobStatus::Ready
            ));
        }

        #[test]
        fn choices_apply_to_remaining_jobs_by_track_order() {
            let (shared, id) = shared_with_job();
            let remaining_id = {
                let mut state = lock(&shared);
                let mut job = EncodingJob::new(PathBuf::from("/tmp/episode-2.mkv"));
                job.audio_tracks = audio_tracks(4);
                job.track_selection.audio_indices = vec![0, 3];
                job.track_selection.audio_to_opus = vec![3];
                job.status = JobStatus::AwaitingConfig;
                state.queue.push(job)
            };

            let (code, body) = job_tracks_set(
                &shared,
                &json!({
                    "id": id,
                    "audio_indices": [1],
                    "audio_to_opus": [1],
                    "remux_only": true,
                    "apply_to_remaining": true,
                }),
            );

            assert_eq!(code, 200);
            assert_eq!(body["applied"], 2);
            let state = lock(&shared);
            let remaining = state.queue.job_by_id(remaining_id).unwrap();
            assert_eq!(remaining.track_selection.audio_indices, vec![1, 3]);
            assert_eq!(remaining.track_selection.audio_to_opus, vec![1, 3]);
            assert!(!remaining.remux_only);
            assert!(matches!(remaining.status, JobStatus::Ready));
        }

        /// Each remaining job keeps the remux decision made for its own codec.
        #[test]
        fn apply_to_remaining_keeps_each_jobs_own_remux_flag() {
            let (shared, id) = shared_with_job();
            let av1_id = {
                let mut state = lock(&shared);
                state.queue.job_by_id_mut(id).unwrap().status = JobStatus::AwaitingConfig;
                let mut job = EncodingJob::new(PathBuf::from("/tmp/already-av1.mkv"));
                job.remux_only = true;
                job.status = JobStatus::AwaitingConfig;
                state.queue.push(job)
            };

            let (code, body) =
                job_tracks_set(&shared, &json!({"id": id, "apply_to_remaining": true}));

            assert_eq!(code, 200);
            assert_eq!(body["remux_only"], json!(false));
            let state = lock(&shared);
            let av1 = state.queue.job_by_id(av1_id).unwrap();
            assert!(av1.remux_only);
            assert!(matches!(av1.status, JobStatus::Ready));
        }

        /// Jobs awaiting their tracks under `live`, bound to `target`.
        fn awaiting(
            live: VideoCodec,
            target: Option<VideoCodec>,
            count: usize,
        ) -> (SharedState, Vec<u64>) {
            let mut state = DaemonState::new(AppConfig::default());
            state.use_codec(live);
            let ids = (0..count).map(|i| {
                let mut job = EncodingJob::new(PathBuf::from(format!("/tmp/av1c-m{i}.mkv")));
                job.audio_tracks = audio_tracks(3);
                job.status = JobStatus::AwaitingConfig;
                job.target = target;
                state.queue.push(job)
            });
            let ids = ids.collect();
            (Arc::new(Mutex::new(state)), ids)
        }

        fn states(shared: &SharedState) -> Vec<(bool, Option<VideoCodec>)> {
            let state = lock(shared);
            let jobs = state.queue.state.jobs.iter();
            jobs.map(|job| (matches!(job.status, JobStatus::Ready), job.target))
                .collect()
        }

        #[test]
        fn codec_consent_rejects_stale_requests() {
            let (av1, vvc) = (Some(VideoCodec::Av1), Some(VideoCodec::Vvc));
            for (live, bound, request, expected) in [
                (VideoCodec::Vvc, None, json!({"target": "av1"}), 409),
                (VideoCodec::Vvc, None, json!({"target": "av2"}), 409),
                (VideoCodec::Vvc, None, json!({}), 409),
                (VideoCodec::Vvc, av1, json!({"target": "vvc"}), 409),
                (VideoCodec::Av1, None, json!({}), 409),
                (VideoCodec::Av1, vvc, json!({"target": "av1"}), 409),
                (VideoCodec::Vvc, None, json!({"target": "h264"}), 400),
                (
                    VideoCodec::Vvc,
                    None,
                    json!({"target": "vvc", "remux_only": true}),
                    400,
                ),
                (
                    VideoCodec::Vvc,
                    None,
                    json!({"target": "vvc", "apply_to_remaining": true}),
                    400,
                ),
            ] {
                let (shared, ids) = awaiting(live, bound, 1);
                let mut body = request.clone();
                body["id"] = json!(ids[0]);
                body["audio_indices"] = json!([2]);
                let (code, _) = job_tracks_set(&shared, &body);
                assert_eq!(code, expected, "{live:?} {bound:?} {request}");
                assert_eq!(states(&shared), [(false, bound)], "{request}");
                let state = lock(&shared);
                let job = state.queue.job_by_id(ids[0]).unwrap();
                assert!(job.track_selection.audio_indices.is_empty(), "{request}");
            }
        }

        fn sdr_source() -> VideoMetadata {
            VideoMetadata {
                width: 1920,
                height: 1080,
                hdr_type: HdrType::Sdr,
                dv_profile: None,
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "hevc".to_string(),
                frame_rate_num: 24,
                frame_rate_den: 1,
                duration_secs: 60.0,
            }
        }

        #[test]
        fn vvc_confirms_hdr_files_that_were_waiting() {
            for (temporary, expected) in [(false, 200), (true, 409)] {
                let (shared, ids) = awaiting(VideoCodec::Vvc, None, 1);
                {
                    let mut state = lock(&shared);
                    let job = state.queue.job_by_id_mut(ids[0]).unwrap();
                    job.metadata = Some(VideoMetadata {
                        hdr_type: HdrType::Pq,
                        ..sdr_source()
                    });
                    job.temporary = temporary;
                }
                let body = json!({"id": ids[0], "target": "vvc"});
                assert_eq!(job_tracks_set(&shared, &body).0, expected);
                assert_eq!(states(&shared)[0].0, !temporary);
            }
        }

        #[test]
        fn av2_confirmation_requires_the_daemons_mp4_probe() {
            use crate::config::ProbeStatus;
            let (shared, ids) = awaiting(VideoCodec::Av2, None, 1);
            let request =
                |target: &str| job_tracks_set(&shared, &json!({"id":ids[0],"target":target})).0;
            {
                let mut state = lock(&shared);
                state.config.output.container = "webm".into();
                state.deps.codecs.av2_mp4 = ProbeStatus::DecodeFailed;
                let job = state.queue.job_by_id_mut(ids[0]).unwrap();
                job.metadata = Some(sdr_source());
                job.generate_output_path(&crate::config::OutputConfig::default(), VideoCodec::Av2);
            }
            assert_eq!(request("av2"), 409);
            assert_eq!(states(&shared), [(false, None)]);
            lock(&shared).deps.codecs.av2_mp4 = ProbeStatus::Available;
            assert_eq!(request("vvc"), 409);
            assert_eq!(request("av2"), 200);
            let state = lock(&shared);
            let job = state.queue.job_by_id(ids[0]).unwrap();
            assert_eq!(job.target, Some(VideoCodec::Av2));
            assert_eq!(
                job.output_path.as_deref().and_then(Path::file_name),
                Some(std::ffi::OsStr::new("av1c-m0_av2.mp4"))
            );
        }

        #[test]
        fn vvc_settings_need_a_container_the_daemon_can_write() {
            use crate::config::{Encoder, ProbeStatus};
            let (shared, ids) = awaiting(VideoCodec::Av1, Some(VideoCodec::Av1), 1);
            {
                let mut state = lock(&shared);
                state.codec_override = None;
                state.deps.codecs.vvc_mp4 = ProbeStatus::DecodeFailed;
                let job = state.queue.job_by_id_mut(ids[0]).unwrap();
                job.metadata = Some(sdr_source());
                job.status = JobStatus::Ready;
            }
            let save = |encoder: &str, container: &str| {
                let body = json!({"encoder": encoder, "output": {"container": container}});
                settings_post(&shared, &body, true).0
            };

            for container in ["mp4", "webm"] {
                assert_eq!(save("Vvenc", container), 409, "{container}");
                assert_eq!(lock(&shared).config.encoder, Encoder::SvtAv1);
                assert_eq!(states(&shared), [(true, Some(VideoCodec::Av1))]);
            }
            assert_eq!(save("Vvenc", "mkv"), 200);
            assert_eq!(states(&shared), [(false, None)]);
            assert_eq!(save("Vvenc", "mp4"), 409);

            let confirm =
                |target: &str| job_tracks_set(&shared, &json!({"id": ids[0], "target": target})).0;
            assert_eq!(confirm("av1"), 409);
            assert_eq!(confirm("vvc"), 200);
            {
                let state = lock(&shared);
                let job = state.queue.job_by_id(ids[0]).unwrap();
                let name = job.output_path.as_deref().and_then(Path::file_name);
                assert_eq!(name, Some(std::ffi::OsStr::new("av1c-m0_vvc.mkv")));
            }

            // A build that lost the encoder does not lock the settings.
            lock(&shared).deps.codecs.vvc_mkv = ProbeStatus::MissingEncoder;
            let body = json!({"vvc": {"qp": 30}});
            assert_eq!(settings_post(&shared, &body, true).0, 200);
            assert_eq!(save("SvtAv1", "mkv"), 200);
            assert_eq!(states(&shared), [(false, None)]);
        }

        #[test]
        fn codec_probe_decides_what_can_be_confirmed() {
            use crate::config::ProbeStatus;
            for (status, error) in [
                (ProbeStatus::Checking, Some(Msg::ErrCodecChecking)),
                (ProbeStatus::MissingEncoder, Some(Msg::ErrCodecUnavailable)),
                (ProbeStatus::DecodeFailed, Some(Msg::ErrCodecUnavailable)),
                (ProbeStatus::Available, None),
            ] {
                let (shared, ids) = awaiting(VideoCodec::Vvc, None, 1);
                let mut state = lock(&shared);
                state.config.output.container = "mp4".to_string();
                state.deps.codecs.vvc_mp4 = status;
                state.queue.job_by_id_mut(ids[0]).unwrap().metadata = Some(sdr_source());
                drop(state);

                let request = json!({"id": ids[0], "target": "vvc"});
                let (code, body) = job_tracks_set(&shared, &request);

                let expected = error.map(|msg| {
                    json!(
                        t(crate::i18n::Language::English, msg)
                            .replace("{codec}", "H.266 / VVC")
                            .replace("{container}", "MP4")
                    )
                });
                assert_eq!(body.get("error"), expected.as_ref(), "{status:?}");
                assert_eq!(code, if error.is_some() { 409 } else { 200 });
                assert_eq!(states(&shared)[0].0, error.is_none(), "{status:?}");
            }
        }

        #[test]
        fn codec_safety_keeps_staged_files() {
            let root = std::env::temp_dir().join(format!("av1c_codec_rip_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            let rip = crate::disc::staging::staged_rip(&root, std::process::id());
            let before = std::fs::read(&rip).unwrap();
            let (shared, ids) = awaiting(VideoCodec::Vvc, None, 1);
            {
                let mut state = lock(&shared);
                state.config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
                let job = state.queue.job_by_id_mut(ids[0]).unwrap();
                job.path = rip.clone();
                job.temporary = true;
                job.metadata = Some(sdr_source());
            }

            let request = json!({"id": ids[0], "target": "vvc"});
            let (code, body) = job_tracks_set(&shared, &request);
            assert_eq!(code, 409);
            assert_eq!(
                body["error"],
                json!(t(
                    crate::i18n::Language::English,
                    Msg::ErrExperimentalSource
                ))
            );
            assert_eq!(states(&shared), [(false, None)]);

            let mut state = lock(&shared);
            let config = state.config.clone();
            let jobs = &mut state.queue.state.jobs;
            assert_eq!(
                crate::disc::staging::release_finished(jobs),
                Vec::<PathBuf>::new()
            );
            crate::disc::staging::sweep_orphans(&config, jobs, Duration::ZERO);
            assert_eq!(std::fs::read(&rip).unwrap(), before);
            drop(state);
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn codec_safety_blocks_rips_and_switches_with_unfinished_titles() {
            let (shared, ids) = awaiting(VideoCodec::Av1, Some(VideoCodec::Av1), 1);
            let conflict = |next| codec_conflict(&lock(&shared), next).is_some();
            assert!(!conflict(VideoCodec::Vvc));
            lock(&shared).queue.job_by_id_mut(ids[0]).unwrap().temporary = true;
            assert!(conflict(VideoCodec::Vvc) && conflict(VideoCodec::Av2));
            assert!(!conflict(VideoCodec::Av1));
            lock(&shared).queue.job_by_id_mut(ids[0]).unwrap().status = JobStatus::Done;
            assert!(!conflict(VideoCodec::Vvc));
            lock(&shared).disc.active = true;
            assert!(conflict(VideoCodec::Vvc));

            // The refusal comes before anything about the disc is checked.
            lock(&shared).disc.active = false;
            lock(&shared).use_codec(VideoCodec::Vvc);
            let (disc_tx, _disc_rx) = std::sync::mpsc::channel();
            let (code, body) = discs_rip(&shared, &disc_tx, &json!({"titles": [1]}));
            assert_eq!(code, 409);
            assert_eq!(
                body["error"],
                json!(t(crate::i18n::Language::English, Msg::ErrExperimentalDisc))
            );
        }

        #[test]
        fn codec_consent_binds_only_the_confirmed_job() {
            let (shared, ids) = awaiting(VideoCodec::Vvc, None, 2);
            let (code, body) = job_tracks_set(&shared, &json!({"id": ids[0], "target": "vvc"}));
            assert_eq!(code, 200, "{body}");
            assert_eq!(
                states(&shared),
                [(true, Some(VideoCodec::Vvc)), (false, None)]
            );
            let state = lock(&shared);
            let job = state.queue.job_by_id(ids[0]).unwrap();
            assert_eq!(job.output_path, Some(PathBuf::from("/tmp/av1c-m0_vvc.mkv")));
        }

        #[test]
        fn codec_consent_bulk_confirms_a_return_to_av1() {
            let bound = (true, Some(VideoCodec::Av1));
            let (shared, ids) = awaiting(VideoCodec::Av1, None, 3);
            let mut body = json!({"id": ids[0], "apply_to_remaining": true});
            assert_eq!(job_tracks_set(&shared, &body).0, 409);
            assert_eq!(states(&shared), [(false, None); 3]);

            body["target"] = json!("av1");
            let (code, reply) = job_tracks_set(&shared, &body);
            assert_eq!((code, &reply["applied"]), (200, &json!(3)));
            assert_eq!(states(&shared), [bound; 3]);

            // A client that does not name the codec confirms only AV1 jobs.
            let (shared, ids) = awaiting(VideoCodec::Av1, Some(VideoCodec::Av1), 3);
            lock(&shared).queue.job_by_id_mut(ids[2]).unwrap().target = None;
            let body = json!({"id": ids[0], "apply_to_remaining": true});
            assert_eq!(job_tracks_set(&shared, &body).0, 200);
            assert_eq!(states(&shared), [bound, bound, (false, None)]);
        }

        /// A job that is already encoding refuses track edits.
        #[test]
        fn encoding_jobs_refuse_track_edits() {
            let (shared, id) = shared_with_job();
            lock(&shared).queue.job_by_id_mut(id).unwrap().status =
                JobStatus::Encoding { progress: 10.0 };

            let (code, _) = job_tracks_set(&shared, &json!({"id": id, "audio_indices": [0]}));
            assert_eq!(code, 409);
        }

        /// The remux flag round-trips, and the output path is regenerated with
        /// it: a remux keeps the source container and its own suffix.
        #[test]
        fn remux_only_round_trips_and_renames_the_output() {
            let (shared, id) = shared_with_job();

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "remux_only": true}));
            assert_eq!(code, 200);
            assert_eq!(body["remux_only"], json!(true));

            let output = lock(&shared)
                .queue
                .job_by_id(id)
                .unwrap()
                .output_path
                .clone()
                .expect("remux job has an output path");
            assert_eq!(output.file_name().unwrap(), "movie_remux.mkv");

            // And back again, onto the encode branch's suffix.
            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "remux_only": false}));
            assert_eq!(code, 200);
            assert_eq!(body["remux_only"], json!(false));
            let state = lock(&shared);
            let job = state.queue.job_by_id(id).unwrap();
            assert!(!job.remux_only);
            assert_eq!(
                job.output_path.as_ref().unwrap().file_name().unwrap(),
                "movie_av1.mkv"
            );
        }

        /// An absent `remux` field leaves the stored decision unchanged.
        #[test]
        fn omitting_remux_only_leaves_it_alone() {
            let (shared, id) = shared_with_job();
            lock(&shared).queue.job_by_id_mut(id).unwrap().remux_only = true;

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "audio_indices": [0]}));

            assert_eq!(code, 200);
            assert_eq!(body["remux_only"], json!(true));
            assert!(lock(&shared).queue.job_by_id(id).unwrap().remux_only);
        }

        /// Absent track lists leave the stored selection unchanged.
        #[test]
        fn omitting_track_lists_leaves_the_selection_alone() {
            let (shared, id) = shared_with_job();
            {
                let mut state = lock(&shared);
                let job = state.queue.job_by_id_mut(id).unwrap();
                job.subtitle_tracks = vec![crate::tracks::SubtitleTrack {
                    index: 3,
                    language: None,
                    codec: "subrip".to_string(),
                    title: None,
                    forced: false,
                    external: None,
                    external_stream: 0,
                }];
                job.track_selection.audio_indices = vec![0, 2];
                job.track_selection.audio_to_opus = vec![2];
                job.track_selection.subtitle_indices = vec![3];
            }

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "remux_only": true}));

            assert_eq!(code, 200);
            assert_eq!(body["audio_indices"], json!([0, 2]));
            assert_eq!(body["audio_to_opus"], json!([2]));
            assert_eq!(body["subtitle_indices"], json!([3]));
        }

        /// A source with no Dolby Vision layer has no DV decision to make.
        #[test]
        fn dv_mode_is_rejected_for_a_non_dv_job() {
            let (shared, id) = shared_with_job();

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "keep"}));

            assert_eq!(code, 400);
            assert!(
                body["error"].as_str().unwrap().contains("Dolby Vision"),
                "unexpected error: {}",
                body["error"]
            );
            assert!(lock(&shared).queue.job_by_id(id).unwrap().dv_mode.is_none());
        }

        /// Keeping DV is refused on any encoder but SVT-AV1, which is the only
        /// one that can write the RPU.
        #[test]
        fn keeping_dv_is_refused_when_the_encoder_cannot_write_the_rpu() {
            let (shared, id) = shared_with_dv_job(Encoder::Nvenc, Some(8));

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "keep"}));
            assert_eq!(code, 400);
            assert!(
                body["error"].as_str().unwrap().contains("RPU"),
                "unexpected error: {}",
                body["error"]
            );

            // Converting to HDR10 is still allowed on that encoder.
            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "hdr10"}));
            assert_eq!(code, 200);
            assert_eq!(body["dv_mode"], json!("hdr10"));
        }

        /// A keep mode chosen under SVT-AV1 reads and saves as HDR10 after a
        /// switch to a hardware encoder.
        #[test]
        fn a_stored_keep_mode_saves_as_hdr10_on_a_hardware_encoder() {
            let (shared, id) = shared_with_dv_job(Encoder::Nvenc, Some(8));
            lock(&shared).queue.job_by_id_mut(id).unwrap().dv_mode = Some(DvMode::KeepDolbyVision);

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "keep"}));
            assert_eq!(code, 200, "{body}");
            assert_eq!(body["dv_mode"], json!("hdr10"));
        }

        /// On SVT-AV1 the choice is real and round-trips.
        #[test]
        fn dv_mode_round_trips_on_svt_av1() {
            let (shared, id) = shared_with_dv_job(Encoder::SvtAv1, Some(7));

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "keep"}));
            assert_eq!(code, 200);
            assert_eq!(body["dv_mode"], json!("keep"));
            assert_eq!(
                lock(&shared).queue.job_by_id(id).unwrap().dv_mode,
                Some(DvMode::KeepDolbyVision)
            );

            let (code, _) = job_tracks_set(&shared, &json!({"id": id, "dv_mode": "nonsense"}));
            assert_eq!(code, 400);
        }

        /// Turning remux off on a DV source resolves the DV mode.
        #[test]
        fn leaving_remux_resolves_a_pending_dv_decision() {
            let (shared, id) = shared_with_dv_job(Encoder::SvtAv1, Some(5));
            lock(&shared).queue.job_by_id_mut(id).unwrap().remux_only = true;

            let (code, body) = job_tracks_set(&shared, &json!({"id": id, "remux_only": false}));

            assert_eq!(code, 200);
            // Profile 5 has no HDR10-compatible base layer.
            assert_eq!(body["dv_mode"], json!("hdr10"));
        }

        /// The encoding guard covers the per-job options, not just tracks.
        #[test]
        fn encoding_jobs_refuse_option_edits() {
            let (shared, id) = shared_with_dv_job(Encoder::SvtAv1, Some(8));
            lock(&shared).queue.job_by_id_mut(id).unwrap().status =
                JobStatus::Encoding { progress: 10.0 };

            let (code, _) = job_tracks_set(
                &shared,
                &json!({"id": id, "remux_only": true, "dv_mode": "keep"}),
            );

            assert_eq!(code, 409);
            let state = lock(&shared);
            let job = state.queue.job_by_id(id).unwrap();
            assert!(!job.remux_only);
            assert!(job.dv_mode.is_none());
        }
    }
}
