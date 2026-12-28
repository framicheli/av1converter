use crate::analyzer::{DvMode, HdrType, VideoMetadata};
use crate::config::{AudioConfig, Encoder, OutputConfig, TrackPresetConfig, VideoCodec};
use crate::tracks::{AudioTrack, SubtitleTrack, TrackSelection};
use std::collections::HashSet;
use std::fs::{File, Metadata};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tracing::warn;

/// Filesystem identity captured while a source is analyzed. The encoder
/// re-checks it before doing any work and before an automatic source deletion;
/// a file replaced at the same path no longer matches.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SourceIdentity {
    len: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    /// Volume serial number and file index; `None` in identities saved
    /// without them.
    #[cfg(windows)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file_id: Option<WindowsFileId>,
}

/// Volume serial number and file index of a file on Windows.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct WindowsFileId {
    volume: u32,
    index: u64,
}

impl SourceIdentity {
    /// Identity from `metadata` alone, without a Windows file id.
    pub fn from_metadata(metadata: &Metadata) -> Self {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        Self {
            len: metadata.len(),
            modified: metadata.modified().ok(),
            created: metadata.created().ok(),
            #[cfg(unix)]
            dev: metadata.dev(),
            #[cfg(unix)]
            ino: metadata.ino(),
            #[cfg(windows)]
            file_id: None,
        }
    }

    /// Identity of the open `file`, with its Windows file id.
    pub fn from_file(file: &File) -> std::io::Result<Self> {
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut identity = Self::from_metadata(&file.metadata()?);
        #[cfg(windows)]
        {
            identity.file_id = Some(windows_file_id(file)?);
        }
        Ok(identity)
    }

    pub fn from_path(path: impl AsRef<Path>) -> std::io::Result<Self> {
        #[cfg(windows)]
        {
            Self::from_file(&open_for_identity(path.as_ref())?)
        }
        #[cfg(not(windows))]
        {
            std::fs::metadata(path).map(|metadata| Self::from_metadata(&metadata))
        }
    }

    /// Whether `current` is the file this identity was taken from. An
    /// identity without a Windows file id compares every other field.
    pub fn matches(&self, current: &Self) -> bool {
        #[cfg(windows)]
        if self.file_id.is_none() {
            return *self
                == Self {
                    file_id: None,
                    ..current.clone()
                };
        }
        self == current
    }

    pub fn matches_path(&self, path: impl AsRef<Path>) -> bool {
        Self::from_path(path).is_ok_and(|current| self.matches(&current))
    }

    pub fn size_bytes(&self) -> u64 {
        self.len
    }
}

/// Opens `path` for reading its attributes only, directories included.
#[cfg(windows)]
fn open_for_identity(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE,
    };

    std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
}

/// Volume serial number and file index of the open `file`.
#[cfg(windows)]
fn windows_file_id(file: &File) -> std::io::Result<WindowsFileId> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };

    // SAFETY: `BY_HANDLE_FILE_INFORMATION` is plain data; all-zero is a valid
    // value for the call to overwrite.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: the handle belongs to `file`, which outlives the call, and
    // `info` is a valid, writable struct.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &raw mut info) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(WindowsFileId {
        volume: info.dwVolumeSerialNumber,
        index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    })
}

/// Status of a job in the encoding queue
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum JobStatus {
    /// Waiting to be processed
    Pending,
    /// Being extracted from a disc. The percentage is not persisted.
    Ripping {
        #[serde(skip)]
        progress: f64,
    },
    /// Being analyzed via ffprobe
    Analyzing,
    /// Waiting for track configuration
    AwaitingConfig,
    /// Ready to encode
    Ready,
    /// Currently encoding. The percentage is not persisted: a reloaded
    /// `Encoding` job restarts from zero.
    Encoding {
        #[serde(skip)]
        progress: f64,
    },
    /// Searching the CRF on samples before encoding. The percentage is not
    /// persisted.
    Searching {
        #[serde(skip)]
        progress: f64,
    },
    /// Running VMAF quality check after encoding
    Verifying,
    /// Successfully encoded (no VMAF run)
    Done,
    /// Encoded with VMAF score meeting threshold
    DoneWithVmaf { score: f64 },
    /// Encoded successfully but VMAF check could not run
    DoneVmafFailed { reason: String },
    /// Not encoded: cancelled, or a disc title the rip never reached
    Skipped { reason: String },
    /// Error occurred
    Error { message: String },
    /// Encoded but quality below threshold (mean and/or min sampled frame)
    QualityWarning {
        vmaf: f64,
        min_score: f64,
        threshold: f64,
    },
}

impl JobStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Done
                | Self::DoneWithVmaf { .. }
                | Self::DoneVmafFailed { .. }
                | Self::Skipped { .. }
                | Self::Error { .. }
                | Self::QualityWarning { .. }
        )
    }

    /// A probe result only belongs to a job still waiting for one.
    pub fn awaits_analysis(&self) -> bool {
        matches!(self, Self::Analyzing | Self::Pending)
    }
}

/// The target of a job from a queue file without the field.
#[allow(clippy::unnecessary_wraps)]
fn av1_target() -> Option<VideoCodec> {
    Some(VideoCodec::Av1)
}

/// An encoding job in the queue
// Independent facts about one job, read one at a time.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EncodingJob {
    pub path: PathBuf,
    pub metadata: Option<VideoMetadata>,
    pub audio_tracks: Vec<AudioTrack>,
    pub subtitle_tracks: Vec<SubtitleTrack>,
    pub track_selection: TrackSelection,
    pub status: JobStatus,
    pub output_path: Option<PathBuf>,
    pub crf: Option<u8>,
    pub source_size: Option<u64>,
    /// Source identity captured by the successful analysis.
    #[serde(default)]
    pub source_identity: Option<SourceIdentity>,
    pub output_size: Option<u64>,
    pub source_deleted: bool,
    pub source_kept_vmaf: Option<f64>,
    /// Why a job that met the VMAF threshold kept its source. `None` in a
    /// queue file that does not carry the field.
    #[serde(default)]
    pub source_kept_reason: Option<crate::encoder::KeepReason>,
    /// The crop and deinterlace applied by the last encode. `None` when it
    /// applied none, and in a queue file that does not carry the field.
    #[serde(default)]
    pub picture: Option<crate::analyzer::picture::PictureFilter>,
    pub remux_only: bool,
    /// Dolby Vision handling; `None` until the user has chosen (DV sources only)
    pub dv_mode: Option<DvMode>,
    /// A ripped title staged for encoding, deleted once the encode finishes.
    /// Absent from a queue file that does not carry the field.
    #[serde(default)]
    pub temporary: bool,
    /// The codec this job may be encoded to. `None` once a codec change asks
    /// for a new choice. AV1 is also the initial value, so it does not show
    /// that the tracks were confirmed; an experimental codec does.
    #[serde(default = "av1_target")]
    pub target: Option<VideoCodec>,
    /// Ended before the current session's counts began, so it is in none.
    #[serde(skip)]
    pub ended_earlier: bool,
}

impl EncodingJob {
    /// Create a new encoding job
    pub fn new(path: PathBuf) -> Self {
        let source_size = std::fs::metadata(&path).ok().map(|m| m.len());
        Self {
            path,
            metadata: None,
            audio_tracks: Vec::new(),
            subtitle_tracks: Vec::new(),
            track_selection: TrackSelection::default(),
            status: JobStatus::Pending,
            output_path: None,
            crf: None,
            source_size,
            source_identity: None,
            output_size: None,
            source_deleted: false,
            source_kept_vmaf: None,
            source_kept_reason: None,
            picture: None,
            remux_only: false,
            dv_mode: None,
            temporary: false,
            target: av1_target(),
            ended_earlier: false,
        }
    }

    /// Record the crop and deinterlace an encode applies; a filter that
    /// changes nothing clears the record.
    pub fn set_picture(&mut self, filter: crate::analyzer::picture::PictureFilter) {
        self.picture = filter.chain().is_some().then_some(filter);
    }

    /// Whether the job failed or was cancelled and can run again. A ripped
    /// title without metadata may be a partial file.
    pub fn can_retry(&self) -> bool {
        matches!(
            self.status,
            JobStatus::Error { .. } | JobStatus::Skipped { .. }
        ) && !self.source_deleted
            && !(self.temporary && self.metadata.is_none())
    }

    /// Where the output of a finished encode is.
    pub fn finished_output(&self) -> Option<&Path> {
        matches!(
            self.status,
            JobStatus::Done
                | JobStatus::DoneWithVmaf { .. }
                | JobStatus::DoneVmafFailed { .. }
                | JobStatus::QualityWarning { .. }
        )
        .then_some(self.output_path.as_deref())
        .flatten()
    }

    /// Queue a job that ended without an output again, `current` being its
    /// source now. Returns whether the source needs a new analysis: it has
    /// none, or the file is no longer the one that was analysed.
    pub fn prepare_retry(
        &mut self,
        current: &SourceIdentity,
        output: &OutputConfig,
        encoder: Encoder,
        live: VideoCodec,
    ) -> bool {
        self.ended_earlier = false;
        self.crf = None;
        self.output_size = None;
        self.picture = None;
        self.source_kept_vmaf = None;
        self.source_kept_reason = None;
        self.source_size = Some(current.size_bytes());
        let analysed = self.metadata.is_some()
            && self
                .source_identity
                .as_ref()
                .is_some_and(|identity| identity.matches(current));
        if analysed {
            // Analysis stops before the tracks are confirmed when a ripped
            // title has nowhere to go.
            let target = self.target;
            let confirmed = self.output_path.is_some() && target == Some(live);
            // A request to keep Dolby Vision stands even if this encoder cannot
            // write it: it is what keeps the source from being deleted.
            let dv_mode = self.dv_mode;
            let selection = std::mem::take(&mut self.track_selection);
            apply_track_config(
                self,
                selection,
                self.remux_only,
                dv_mode,
                output,
                encoder,
                live,
            );
            if !confirmed {
                self.target = target;
                self.status = JobStatus::AwaitingConfig;
            }
            if target != Some(live) {
                self.retarget(live, output, encoder);
            }
        } else {
            self.forget_analysis();
            self.status = JobStatus::Analyzing;
        }
        !analysed
    }

    /// Clear what the analysis found and the choices made from it.
    pub fn forget_analysis(&mut self) {
        self.metadata = None;
        self.source_identity = None;
        self.audio_tracks.clear();
        self.subtitle_tracks.clear();
        self.track_selection = TrackSelection::default();
        self.output_path = None;
        self.remux_only = false;
        self.dv_mode = None;
        self.target = self.target.filter(|codec| !codec.is_experimental());
    }

    /// The codec this job is for, `live` while it has no target.
    pub fn codec(&self, live: VideoCodec) -> VideoCodec {
        self.target.unwrap_or(live)
    }

    /// The experimental codec this job is bound to.
    pub fn experimental(&self) -> Option<VideoCodec> {
        self.target.filter(|codec| codec.is_experimental())
    }

    /// What `crf` is called for this job's codec.
    pub fn quality_label(&self) -> &'static str {
        if self.target == Some(VideoCodec::Vvc) {
            "QP"
        } else {
            "CRF"
        }
    }

    /// Ask for a new choice of target after the codec in the settings became
    /// `live`. A waiting job returns to track configuration with defaults for
    /// that codec; one still being analysed only loses its target. Running
    /// and finished jobs keep theirs.
    pub fn retarget(&mut self, live: VideoCodec, output: &OutputConfig, encoder: Encoder) {
        match self.status {
            JobStatus::Pending | JobStatus::Analyzing | JobStatus::Ripping { .. } => {
                self.target = None;
            }
            JobStatus::AwaitingConfig | JobStatus::Ready => {
                self.target = None;
                self.status = JobStatus::AwaitingConfig;
                let source = self.metadata.as_ref();
                self.remux_only = live == VideoCodec::Av1
                    && source.is_some_and(|meta| {
                        crate::analyzer::classifier::is_av1_codec(&meta.codec_name)
                    });
                self.dv_mode = source
                    .filter(|meta| !self.remux_only && meta.hdr_type == HdrType::DolbyVision)
                    .map(|meta| resolved_dv_mode(encoder, meta.dv_profile));
                self.generate_output_path(output, live);
            }
            _ => {}
        }
    }

    pub fn filename(&self) -> String {
        self.path.file_name().map_or_else(
            || "Unknown".to_string(),
            |n| n.to_string_lossy().to_string(),
        )
    }

    pub fn resolution_string(&self) -> String {
        self.metadata
            .as_ref()
            .map_or_else(|| "Unknown".to_string(), VideoMetadata::resolution_string)
    }

    pub fn hdr_string(&self) -> &str {
        self.metadata
            .as_ref()
            .map_or("Unknown", VideoMetadata::hdr_string)
    }

    /// Generate the output path based on config.
    ///
    /// A temporary source ignores `same_directory` and needs a configured
    /// output directory; its own directory is the staging directory. Without
    /// one the path is left as it stands and the job does not encode.
    ///
    /// The name follows the job's target, or `live`, the codec in the
    /// settings, as a preview while the job has none.
    pub fn generate_output_path(&mut self, output_config: &OutputConfig, live: VideoCodec) {
        let codec = self.codec(live);
        let output_config = &output_config.for_codec(codec);
        let stem = self.path.file_stem().unwrap_or_default().to_string_lossy();
        let default_parent = || self.path.parent().unwrap_or(Path::new(".")).to_path_buf();
        let parent = if self.temporary {
            let Some(dir) = output_config
                .output_directory
                .as_deref()
                .filter(|dir| !dir.is_empty())
            else {
                warn!(
                    "No output directory configured for the ripped file {}",
                    self.path.display()
                );
                return;
            };
            PathBuf::from(dir)
        } else if output_config.same_directory {
            default_parent()
        } else if let Some(ref dir) = output_config.output_directory {
            std::path::PathBuf::from(dir)
        } else {
            default_parent()
        };

        let suffix = if self.remux_only {
            "_remux".to_string()
        } else {
            output_config.suffix.clone()
        };

        let container = if self.remux_only {
            self.path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or(&output_config.container)
                .to_string()
        } else {
            output_config.container.clone()
        };

        let mut output = parent.join(format!("{stem}{suffix}.{container}"));
        if output == self.path {
            // The output never lands on the source, whatever the suffix and
            // container add up to.
            let fallback = codec.default_suffix();
            output = parent.join(format!("{stem}{fallback}.{container}"));
        }
        self.output_path = Some(output);
    }

    /// Bytes saved and the size change as a percentage, if both sizes are
    /// known. The percentage is negative when the encode came out larger than
    /// the source.
    pub fn size_reduction(&self) -> Option<(u64, f64)> {
        match (self.source_size, self.output_size) {
            (Some(source), Some(output)) if source > 0 => {
                let saved = source.saturating_sub(output);
                let change = i128::from(source) - i128::from(output);
                let scaled = change.unsigned_abs().saturating_mul(10_000) / u128::from(source);
                let magnitude = f64::from(u32::try_from(scaled).unwrap_or(u32::MAX)) / 100.0;
                let percent = if change < 0 { -magnitude } else { magnitude };
                Some((saved, percent))
            }
            _ => None,
        }
    }

    /// Signed byte change, positive for space saved and negative for growth.
    pub fn size_change(&self) -> Option<i128> {
        self.source_size
            .zip(self.output_size)
            .map(|(source, output)| i128::from(source) - i128::from(output))
    }
}

/// Recursively collect video files under `dir`. Symlinks are followed, and
/// directories and files are tracked by resolved path: link cycles terminate
/// and a file reachable by two routes is listed once.
pub fn collect_video_files(
    dir: &Path,
    paths: &mut Vec<PathBuf>,
    cancel: &std::sync::atomic::AtomicBool,
) -> std::io::Result<()> {
    collect_video_files_result(dir, paths, None, Some(cancel))
}

/// Recursively collect video files without following links outside `root`.
pub fn collect_video_files_within(
    dir: &Path,
    root: &Path,
    paths: &mut Vec<PathBuf>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) {
    let Ok(root) = root.canonicalize() else {
        return;
    };
    let _ = collect_video_files_result(dir, paths, Some(&root), cancel);
}

fn collect_video_files_result(
    dir: &Path,
    paths: &mut Vec<PathBuf>,
    root: Option<&Path>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> std::io::Result<()> {
    let mut seen_dirs = HashSet::new();
    let mut seen_files = HashSet::new();
    collect_video_files_inner(dir, paths, &mut seen_dirs, &mut seen_files, root, cancel)
}

fn collect_video_files_inner(
    dir: &Path,
    paths: &mut Vec<PathBuf>,
    seen_dirs: &mut HashSet<PathBuf>,
    seen_files: &mut HashSet<PathBuf>,
    root: Option<&Path>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> std::io::Result<()> {
    if cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire)) {
        return Ok(());
    }
    let real_dir = dir.canonicalize()?;
    if root.is_some_and(|root| !real_dir.starts_with(root)) {
        return Ok(());
    }
    if !seen_dirs.insert(real_dir.clone()) {
        return Ok(());
    }

    for entry in std::fs::read_dir(real_dir)? {
        if cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire)) {
            return Ok(());
        }
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if path.is_dir() {
            if let Err(e) =
                collect_video_files_inner(&path, paths, seen_dirs, seen_files, root, cancel)
            {
                warn!("Skipping {}: {e}", path.display());
            }
        } else if is_video_file(&path) {
            let resolved = path.canonicalize();
            if resolved.is_err() && root.is_some() {
                warn!("Skipping {}: it does not resolve", path.display());
                continue;
            }
            let real = resolved.unwrap_or_else(|_| path.clone());
            if root.is_none_or(|root| real.starts_with(root)) && seen_files.insert(real.clone()) {
                paths.push(if root.is_some() { real } else { path });
            }
        }
    }
    Ok(())
}

/// The key a path is compared under: case-folded where the filesystem ignores
/// case, so `Movie_av1.mkv` and `movie_av1.mkv` count as one name.
fn output_key(path: &Path) -> PathBuf {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        PathBuf::from(path.as_os_str().to_string_lossy().to_lowercase())
    } else {
        path.to_path_buf()
    }
}

/// Make every generated output distinct from every queued source and output.
/// Terminal, encoding, and verifying jobs keep their output path.
pub fn make_output_paths_unique(jobs: &mut [EncodingJob]) {
    let keeps_output = |status: &JobStatus| {
        status.is_terminal()
            || matches!(
                status,
                JobStatus::Searching { .. } | JobStatus::Encoding { .. } | JobStatus::Verifying
            )
    };
    let mut used: HashSet<PathBuf> = jobs.iter().map(|job| output_key(&job.path)).collect();
    used.extend(
        jobs.iter()
            .filter(|job| keeps_output(&job.status))
            .filter_map(|job| job.output_path.as_deref().map(output_key)),
    );

    for job in jobs {
        if keeps_output(&job.status) {
            continue;
        }
        let Some(output) = job.output_path.clone() else {
            continue;
        };
        if used.insert(output_key(&output)) && std::fs::symlink_metadata(&output).is_err() {
            continue;
        }

        let parent = output.parent().unwrap_or(Path::new("."));
        let stem = output.file_stem().unwrap_or_default().to_string_lossy();
        let extension = output.extension().map(|ext| ext.to_string_lossy());
        // Suffixes `_2` through `_999`.
        let free = (2..1000)
            .map(|n| {
                let name = extension
                    .as_ref()
                    .map_or_else(|| format!("{stem}_{n}"), |ext| format!("{stem}_{n}.{ext}"));
                parent.join(name)
            })
            .find(|candidate| {
                !used.contains(&output_key(candidate))
                    && std::fs::symlink_metadata(candidate).is_err()
            });

        if let Some(candidate) = free {
            used.insert(output_key(&candidate));
            job.output_path = Some(candidate);
        } else {
            // Left pointing at the taken path; the encoder refuses to
            // overwrite an existing output.
            warn!(
                "No free output name near {} for {}",
                output.display(),
                job.path.display()
            );
        }
    }
}

/// Whether preferred and track language tags match, treating common
/// ISO 639-1 / 639-2 aliases as equal (`en` ↔ `eng`, `it` ↔ `ita`, …).
fn language_matches(preferred: &str, track: &str) -> bool {
    let preferred = preferred.trim();
    let track = track.trim();
    if preferred.eq_ignore_ascii_case(track) {
        return true;
    }
    language_canonical(preferred)
        .zip(language_canonical(track))
        .is_some_and(|(a, b)| a == b)
}

/// Map a 2- or 3-letter language tag to a shared lowercase 3-letter key.
/// BCP-47 region/script subtags are stripped (`en-US` → `en`, `zh-Hans` → `zh`).
pub(crate) fn language_canonical(tag: &str) -> Option<&'static str> {
    let lower = tag.to_ascii_lowercase();
    let primary = lower.split(['-', '_']).next().unwrap_or(lower.as_str());
    match primary {
        "en" | "eng" => Some("eng"),
        "it" | "ita" => Some("ita"),
        "es" | "spa" => Some("spa"),
        "fr" | "fra" | "fre" => Some("fra"),
        "de" | "deu" | "ger" => Some("deu"),
        "zh" | "zho" | "chi" => Some("zho"),
        "ja" | "jpn" => Some("jpn"),
        "ko" | "kor" => Some("kor"),
        "pt" | "por" => Some("por"),
        "ru" | "rus" => Some("rus"),
        "nl" | "nld" | "dut" => Some("nld"),
        "pl" | "pol" => Some("pol"),
        "sv" | "swe" => Some("swe"),
        "no" | "nor" | "nb" | "nob" | "nn" | "nno" => Some("nor"),
        "da" | "dan" => Some("dan"),
        "fi" | "fin" => Some("fin"),
        "cs" | "ces" | "cze" => Some("ces"),
        "hu" | "hun" => Some("hun"),
        "ro" | "ron" | "rum" => Some("ron"),
        "el" | "ell" | "gre" => Some("ell"),
        "tr" | "tur" => Some("tur"),
        "ar" | "ara" => Some("ara"),
        "hi" | "hin" => Some("hin"),
        "he" | "heb" => Some("heb"),
        "th" | "tha" => Some("tha"),
        "vi" | "vie" => Some("vie"),
        "uk" | "ukr" => Some("ukr"),
        "sk" | "slk" | "slo" => Some("slk"),
        "sl" | "slv" => Some("slv"),
        "is" | "isl" | "ice" => Some("isl"),
        "fa" | "fas" | "per" => Some("fas"),
        "hr" | "hrv" => Some("hrv"),
        "sr" | "srp" => Some("srp"),
        "bg" | "bul" => Some("bul"),
        "ca" | "cat" => Some("cat"),
        "id" | "ind" => Some("ind"),
        "ms" | "msa" | "may" => Some("msa"),
        "et" | "est" => Some("est"),
        "lv" | "lav" => Some("lav"),
        "lt" | "lit" => Some("lit"),
        "und" => Some("und"),
        _ => None,
    }
}

/// Select audio and subtitle tracks based on configured language preferences,
/// then apply the configured audio default to whatever was selected.
pub fn auto_select_tracks(job: &mut EncodingJob, config: &TrackPresetConfig, audio: &AudioConfig) {
    let preferred = |language: Option<&str>, wanted: &[String]| {
        language.is_some_and(|l| wanted.iter().any(|p| language_matches(p, l)))
    };
    let preferred_audio: Vec<usize> = job
        .audio_tracks
        .iter()
        .filter(|t| preferred(t.language.as_deref(), &config.preferred_audio_languages))
        .map(|t| t.index)
        .collect();

    job.track_selection.audio_indices = if !preferred_audio.is_empty() {
        preferred_audio
    } else if config.select_all_fallback || config.preferred_audio_languages.is_empty() {
        job.audio_tracks.iter().map(|t| t.index).collect()
    } else {
        job.audio_tracks.first().map_or_default(|t| vec![t.index])
    };

    let preferred_subs: Vec<usize> = job
        .subtitle_tracks
        .iter()
        .filter(|t| preferred(t.language.as_deref(), &config.preferred_subtitle_languages))
        .map(|t| t.index)
        .collect();

    job.track_selection.subtitle_indices = if !preferred_subs.is_empty() {
        preferred_subs
    } else if config.select_all_fallback || config.preferred_subtitle_languages.is_empty() {
        job.subtitle_tracks.iter().map(|t| t.index).collect()
    } else {
        // Preferences set with no match: subtitles stay empty, where audio
        // falls back to the first track.
        Vec::new()
    };

    job.track_selection.apply_audio_default(audio);
}

/// Check if a path is a video file
pub fn is_video_file(path: &Path) -> bool {
    const VIDEO_EXTENSIONS: [&str; 17] = [
        "mp4", "mkv", "avi", "mov", "webm", "m4v", "ts", "m2ts", "mts", "wmv", "flv", "mpg",
        "mpeg", "m2v", "vob", "ogv", "3gp",
    ];

    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        VIDEO_EXTENSIONS
            .iter()
            .any(|&ext| ext.eq_ignore_ascii_case(e))
    })
}

/// The DV mode a job falls back to when nobody has chosen one: the profile's
/// own recommendation on SVT-AV1, HDR10 on every other encoder.
pub fn resolved_dv_mode(encoder: Encoder, dv_profile: Option<u8>) -> DvMode {
    if encoder == Encoder::SvtAv1 {
        DvMode::recommended_for(dv_profile)
    } else {
        DvMode::ToHdr10
    }
}

/// Map one file's choices onto another file by track order. Extra target
/// tracks keep their automatic selection.
fn mapped_selection(
    job: &EncodingJob,
    audio_modes: &[Option<bool>],
    subtitle_selected: &[bool],
) -> TrackSelection {
    let audio_indices = job
        .audio_tracks
        .iter()
        .enumerate()
        .filter(|(position, track)| {
            audio_modes.get(*position).map_or_else(
                || job.track_selection.audio_indices.contains(&track.index),
                Option::is_some,
            )
        })
        .map(|(_, track)| track.index)
        .collect();
    let audio_to_opus = job
        .audio_tracks
        .iter()
        .enumerate()
        .filter(|(position, track)| {
            audio_modes.get(*position).map_or_else(
                || job.track_selection.is_opus(track.index),
                |mode| *mode == Some(true),
            )
        })
        .map(|(_, track)| track.index)
        .collect();
    let subtitle_indices = job
        .subtitle_tracks
        .iter()
        .enumerate()
        .filter(|(position, track)| {
            subtitle_selected
                .get(*position)
                .copied()
                .unwrap_or_else(|| job.track_selection.subtitle_indices.contains(&track.index))
        })
        .map(|(_, track)| track.index)
        .collect();
    TrackSelection {
        audio_indices,
        subtitle_indices,
        audio_to_opus,
    }
}

/// Store one job's track choices and options, bind it to `live` and mark it
/// ready.
pub(crate) fn apply_track_config(
    job: &mut EncodingJob,
    selection: TrackSelection,
    remux_only: bool,
    dv_mode: Option<DvMode>,
    output: &OutputConfig,
    encoder: Encoder,
    live: VideoCodec,
) {
    job.target = Some(live);
    job.track_selection = selection;
    job.remux_only = remux_only;
    job.dv_mode = dv_mode;
    if !remux_only
        && job.dv_mode.is_none()
        && let Some(profile) = job
            .metadata
            .as_ref()
            .filter(|meta| meta.hdr_type == HdrType::DolbyVision)
            .map(|meta| meta.dv_profile)
    {
        job.dv_mode = Some(resolved_dv_mode(encoder, profile));
    }
    job.generate_output_path(output, live);
    job.status = JobStatus::Ready;
}

/// Apply track choices by position to every AV1 job still awaiting its tracks.
/// Jobs without a target are included only with `bind_unbound`.
/// `dv_mode` goes only to Dolby Vision jobs of `source_dv_profile`; other
/// profiles keep their own mode. Returns how many jobs were configured.
#[allow(clippy::too_many_arguments)]
pub fn apply_to_remaining(
    jobs: &mut [EncodingJob],
    audio_modes: &[Option<bool>],
    subtitle_selected: &[bool],
    dv_mode: Option<DvMode>,
    source_dv_profile: Option<u8>,
    output: &OutputConfig,
    encoder: Encoder,
    bind_unbound: bool,
) -> usize {
    let mut applied = 0;
    for job in jobs {
        let eligible = match job.target {
            Some(codec) => codec == VideoCodec::Av1,
            None => bind_unbound,
        };
        if !eligible || !matches!(job.status, JobStatus::AwaitingConfig) {
            continue;
        }
        let selection = mapped_selection(job, audio_modes, subtitle_selected);
        let target_dv = job
            .metadata
            .as_ref()
            .filter(|meta| meta.hdr_type == HdrType::DolbyVision)
            .and_then(|meta| {
                dv_mode
                    .filter(|_| meta.dv_profile == source_dv_profile)
                    .or(job.dv_mode)
            });
        // Remux is decided per file at analysis time from its own codec.
        let target_remux = job.remux_only;
        apply_track_config(
            job,
            selection,
            target_remux,
            target_dv,
            output,
            encoder,
            VideoCodec::Av1,
        );
        applied += 1;
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::OutputConfig;

    /// Two files with the same size and the same modified and created times
    /// in a fresh scratch directory; returns the directory and both paths.
    fn twin_files(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("av1c_twins_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let stamp = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let [a, b] = ["a.mkv", "b.mkv"].map(|name| dir.join(name));
        for path in [&a, &b] {
            let file = File::create(path).unwrap();
            let times = std::fs::FileTimes::new().set_modified(stamp);
            #[cfg(windows)]
            let times = std::os::windows::fs::FileTimesExt::set_created(times, stamp);
            file.set_times(times).unwrap();
        }
        (dir, a, b)
    }

    #[test]
    fn two_files_with_the_same_size_and_times_are_different_sources() {
        let (dir, a, b) = twin_files("distinct");
        let first = SourceIdentity::from_path(&a).unwrap();
        let second = SourceIdentity::from_path(&b).unwrap();
        assert_eq!(first.len, second.len);
        assert_eq!(first.modified, second.modified);
        #[cfg(windows)]
        assert_eq!(first.created, second.created);

        assert_ne!(first, second);
        assert!(first.matches_path(&a));
        assert!(!first.matches_path(&b));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_open_file_has_the_identity_of_its_path() {
        let (dir, a, _) = twin_files("open");
        let file = File::open(&a).unwrap();
        assert_eq!(
            SourceIdentity::from_file(&file).unwrap(),
            SourceIdentity::from_path(&a).unwrap()
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(windows)]
    #[test]
    fn a_saved_file_id_is_reloaded_and_still_tells_the_twin_apart() {
        let (dir, a, b) = twin_files("reload");
        let identity = SourceIdentity::from_path(&a).unwrap();
        let saved = serde_json::to_string(&identity).unwrap();

        let reloaded: SourceIdentity = serde_json::from_str(&saved).unwrap();

        assert!(reloaded.file_id.is_some());
        assert_eq!(reloaded, identity);
        assert!(reloaded.matches_path(&a));
        assert!(!reloaded.matches_path(&b));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(windows)]
    #[test]
    fn an_identity_saved_without_a_file_id_matches_on_the_other_fields() {
        let (dir, a, _) = twin_files("legacy");
        let mut saved = serde_json::to_value(SourceIdentity::from_path(&a).unwrap()).unwrap();
        saved.as_object_mut().unwrap().remove("file_id").unwrap();

        let legacy: SourceIdentity = serde_json::from_value(saved).unwrap();

        assert_eq!(legacy.file_id, None);
        assert!(legacy.matches_path(&a));
        std::fs::write(&a, b"a replacement").unwrap();
        assert!(!legacy.matches_path(&a));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(windows)]
    #[test]
    fn a_malformed_saved_file_id_fails_to_load() {
        let (dir, a, _) = twin_files("malformed");
        let mut saved = serde_json::to_value(SourceIdentity::from_path(&a).unwrap()).unwrap();
        saved["file_id"] = serde_json::json!("not an id");

        assert!(serde_json::from_value::<SourceIdentity>(saved).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// No suffix and container combination puts the output on the source file.
    #[test]
    fn output_path_never_collides_with_the_source() {
        let mut job = EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
        let config = OutputConfig {
            suffix: String::new(),
            container: "mkv".to_string(),
            same_directory: true,
            output_directory: None,
        };

        job.generate_output_path(&config, VideoCodec::Av1);
        let output = job.output_path.clone().unwrap();
        assert_ne!(output, job.path);
        assert_eq!(output, PathBuf::from("/tmp/movie_av1.mkv"));
    }

    /// A source already named like an output still gets a distinct path.
    #[test]
    fn output_path_disambiguates_an_already_suffixed_source() {
        let mut job = EncodingJob::new(PathBuf::from("/tmp/movie_av1.mkv"));
        let config = OutputConfig {
            suffix: String::new(),
            container: "mkv".to_string(),
            same_directory: true,
            output_directory: None,
        };

        job.generate_output_path(&config, VideoCodec::Av1);
        assert_eq!(
            job.output_path.unwrap(),
            PathBuf::from("/tmp/movie_av1_av1.mkv")
        );
    }

    /// Same-named sources in one output directory get distinct outputs, and no
    /// output collides with another queued source.
    #[test]
    fn output_paths_are_unique_across_the_queue() {
        let config = OutputConfig {
            same_directory: false,
            output_directory: Some("/out".to_string()),
            ..OutputConfig::default()
        };
        let mut jobs = vec![
            EncodingJob::new(PathBuf::from("/a/movie.mkv")),
            EncodingJob::new(PathBuf::from("/b/movie.mkv")),
            EncodingJob::new(PathBuf::from("/out/movie_av1.mkv")),
        ];
        for job in &mut jobs {
            job.generate_output_path(&config, VideoCodec::Av1);
        }

        make_output_paths_unique(&mut jobs);

        assert_eq!(
            jobs[0].output_path,
            Some(PathBuf::from("/out/movie_av1_2.mkv"))
        );
        assert_eq!(
            jobs[1].output_path,
            Some(PathBuf::from("/out/movie_av1_3.mkv"))
        );
        assert_eq!(
            jobs[2].output_path,
            Some(PathBuf::from("/out/movie_av1_av1.mkv"))
        );
    }

    #[test]
    fn existing_outputs_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("av1c_output_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let existing = dir.join("movie_av1.mkv");
        std::fs::write(&existing, b"keep").unwrap();

        let mut jobs = vec![EncodingJob::new(dir.join("movie.mkv"))];
        jobs[0].output_path = Some(existing);
        make_output_paths_unique(&mut jobs);

        assert_eq!(jobs[0].output_path, Some(dir.join("movie_av1_2.mkv")));
        assert_eq!(std::fs::read(dir.join("movie_av1.mkv")).unwrap(), b"keep");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn finished_output_paths_never_move_when_the_queue_changes() {
        let finished_output = PathBuf::from("/out/movie_av1.mkv");
        let mut finished = EncodingJob::new(PathBuf::from("/a/movie.mkv"));
        finished.status = JobStatus::Done;
        finished.output_path = Some(finished_output.clone());
        let mut pending = EncodingJob::new(PathBuf::from("/b/movie.mkv"));
        pending.output_path = Some(finished_output.clone());
        let mut jobs = vec![finished, pending];

        make_output_paths_unique(&mut jobs);

        assert_eq!(jobs[0].output_path, Some(finished_output));
        assert_eq!(
            jobs[1].output_path,
            Some(PathBuf::from("/out/movie_av1_2.mkv"))
        );
    }

    #[test]
    fn verifying_output_paths_never_move_when_the_queue_changes() {
        let dir = std::env::temp_dir().join(format!("av1c_verify_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let output = dir.join("movie_av1.mkv");
        std::fs::write(&output, b"encoded").unwrap();

        let mut verifying = EncodingJob::new(PathBuf::from("/a/movie.mkv"));
        verifying.status = JobStatus::Verifying;
        verifying.output_path = Some(output.clone());
        let mut pending = EncodingJob::new(PathBuf::from("/b/movie.mkv"));
        pending.status = JobStatus::AwaitingConfig;
        pending.output_path = Some(output.clone());
        let mut jobs = vec![verifying, pending];

        make_output_paths_unique(&mut jobs);

        assert_eq!(jobs[0].output_path, Some(output));
        assert_eq!(jobs[1].output_path, Some(dir.join("movie_av1_2.mkv")));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A symlink loop terminates, and a file reachable by two routes is
    /// collected once.
    #[cfg(unix)]
    #[test]
    fn recursive_collection_survives_symlink_cycles() {
        let root = std::env::temp_dir().join(format!("av1c_scan_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let inner = root.join("inner");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("clip.mkv"), b"x").unwrap();

        // inner/loop -> root, and a second route to the same file
        std::os::unix::fs::symlink(&root, inner.join("loop")).unwrap();
        std::os::unix::fs::symlink(&inner, root.join("alias")).unwrap();

        let mut found = Vec::new();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        collect_video_files(&root, &mut found, &cancel).unwrap();
        assert_eq!(found.len(), 1, "one file, whatever route reaches it");
        assert!(found[0].ends_with("clip.mkv"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn confined_collection_never_follows_an_escaping_directory() {
        let base = std::env::temp_dir().join(format!("av1c_confined_{}", std::process::id()));
        let root = base.join("root");
        let outside = base.join("outside");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(root.join("inside.mkv"), b"x").unwrap();
        std::fs::write(outside.join("outside.mkv"), b"x").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("escape")).unwrap();

        let mut found = Vec::new();
        collect_video_files_within(&root, &root, &mut found, None);
        assert_eq!(found, vec![root.join("inside.mkv").canonicalize().unwrap()]);

        let _ = std::fs::remove_dir_all(base);
    }

    /// A queue written before disc ripping existed has no `temporary` field.
    #[test]
    fn a_job_without_a_temporary_flag_loads_as_permanent() {
        let mut job = EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
        job.temporary = true;
        let mut value = serde_json::to_value(&job).unwrap();
        assert_eq!(value["temporary"], serde_json::json!(true));

        value.as_object_mut().unwrap().remove("temporary");
        let restored: EncodingJob = serde_json::from_value(value).unwrap();
        assert!(!restored.temporary);
    }

    /// A remux output uses the remux suffix and the source container.
    #[test]
    fn remux_output_differs_from_the_source() {
        let mut job = EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
        job.remux_only = true;
        job.generate_output_path(&OutputConfig::default(), VideoCodec::Av1);
        assert_eq!(
            job.output_path.unwrap(),
            PathBuf::from("/tmp/movie_remux.mkv")
        );
    }

    #[test]
    fn cancelled_collection_returns_no_files() {
        let dir = std::env::temp_dir().join(format!("av1c_cancel_scan_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("clip.mkv"), b"x").unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(true);
        let mut found = Vec::new();

        collect_video_files(&dir, &mut found, &cancel).unwrap();

        assert_eq!(found, Vec::<std::path::PathBuf>::new());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_subfolder_does_not_end_the_walk() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("av1c_unreadable_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("a")).unwrap();
        std::fs::create_dir_all(root.join("b")).unwrap();
        std::fs::write(root.join("b/clip.mkv"), b"x").unwrap();
        std::fs::set_permissions(root.join("a"), std::fs::Permissions::from_mode(0o000)).unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut found = Vec::new();

        let result = collect_video_files(&root, &mut found, &cancel);

        std::fs::set_permissions(root.join("a"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(result.is_ok());
        assert!(found.iter().any(|path| path.ends_with("b/clip.mkv")));
    }

    #[test]
    fn size_reduction_reports_output_growth() {
        let mut job = EncodingJob::new(PathBuf::from("movie.mkv"));
        job.source_size = Some(100);
        job.output_size = Some(125);

        assert_eq!(job.size_reduction(), Some((0, -25.0)));
    }

    #[test]
    fn size_reduction_keeps_fractional_percentages() {
        let mut job = EncodingJob::new(PathBuf::from("movie.mkv"));
        job.source_size = Some(10_000);
        job.output_size = Some(9_950);

        assert_eq!(job.size_reduction(), Some((50, 0.5)));
    }

    fn audio(index: usize, language: &str) -> crate::tracks::AudioTrack {
        crate::tracks::AudioTrack {
            index,
            language: Some(language.to_string()),
            codec: "aac".into(),
            channels: Some(2),
            channel_layout: None,
            title: None,
            bitrate: None,
            sample_rate: None,
        }
    }

    fn subtitle(index: usize, language: &str) -> crate::tracks::SubtitleTrack {
        crate::tracks::SubtitleTrack {
            index,
            language: Some(language.to_string()),
            codec: "subrip".into(),
            title: None,
            forced: false,
            external: None,
            external_stream: 0,
        }
    }

    /// With no preference matching: audio keeps the first track, subtitles
    /// keep none, and `select_all_fallback` or an empty preference list keeps
    /// every track of both kinds.
    #[test]
    fn auto_select_falls_back_by_kind() {
        let job_with_tracks = || {
            let mut job = EncodingJob::new(PathBuf::from("movie.mkv"));
            job.audio_tracks = vec![audio(0, "deu"), audio(1, "fra")];
            job.subtitle_tracks = vec![subtitle(2, "deu"), subtitle(3, "fra")];
            job
        };
        let audio_config = crate::config::AudioConfig::default();

        // Preferences set, nothing matches.
        let mut job = job_with_tracks();
        auto_select_tracks(
            &mut job,
            &crate::config::TrackPresetConfig {
                preferred_audio_languages: vec!["jpn".into()],
                preferred_subtitle_languages: vec!["jpn".into()],
                select_all_fallback: false,
            },
            &audio_config,
        );
        assert_eq!(job.track_selection.audio_indices, vec![0]);
        assert_eq!(job.track_selection.subtitle_indices, Vec::<usize>::new());

        // The same preferences with the fallback on.
        let mut job = job_with_tracks();
        auto_select_tracks(
            &mut job,
            &crate::config::TrackPresetConfig {
                preferred_audio_languages: vec!["jpn".into()],
                preferred_subtitle_languages: vec!["jpn".into()],
                select_all_fallback: true,
            },
            &audio_config,
        );
        assert_eq!(job.track_selection.audio_indices, vec![0, 1]);
        assert_eq!(job.track_selection.subtitle_indices, vec![2, 3]);

        // No preferences at all.
        let mut job = job_with_tracks();
        auto_select_tracks(
            &mut job,
            &crate::config::TrackPresetConfig {
                preferred_audio_languages: Vec::new(),
                preferred_subtitle_languages: Vec::new(),
                select_all_fallback: false,
            },
            &audio_config,
        );
        assert_eq!(job.track_selection.audio_indices, vec![0, 1]);
        assert_eq!(job.track_selection.subtitle_indices, vec![2, 3]);

        // Preferences set, nothing matches, and no tracks to fall back on.
        let mut empty = EncodingJob::new(PathBuf::from("movie.mkv"));
        auto_select_tracks(
            &mut empty,
            &crate::config::TrackPresetConfig {
                preferred_audio_languages: vec!["jpn".into()],
                preferred_subtitle_languages: vec!["jpn".into()],
                select_all_fallback: false,
            },
            &audio_config,
        );
        assert_eq!(empty.track_selection.audio_indices, Vec::<usize>::new());
        assert_eq!(empty.track_selection.subtitle_indices, Vec::<usize>::new());
    }

    #[test]
    fn auto_select_matches_iso639_1_and_2_aliases() {
        let mut job = EncodingJob::new(PathBuf::from("movie.mkv"));
        job.audio_tracks = vec![audio(0, "en"), audio(1, "ita")];
        job.subtitle_tracks = vec![subtitle(2, "eng"), subtitle(3, "it")];
        let tracks = crate::config::TrackPresetConfig {
            preferred_audio_languages: vec!["eng".into()],
            preferred_subtitle_languages: vec!["ita".into()],
            select_all_fallback: false,
        };

        auto_select_tracks(&mut job, &tracks, &crate::config::AudioConfig::default());

        assert_eq!(job.track_selection.audio_indices, vec![0]);
        assert_eq!(job.track_selection.subtitle_indices, vec![3]);
    }

    /// The bibliographic and terminological codes of one language match, as
    /// do their two-letter forms.
    /// On a case-insensitive filesystem, two sources whose names differ only
    /// in case do not get the same output name.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[test]
    fn outputs_differing_only_in_case_are_made_unique() {
        let dir = std::env::temp_dir().join(format!("av1c_case_{}", std::process::id()));
        let out = dir.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let mut first = EncodingJob::new(dir.join("Movie.mkv"));
        first.output_path = Some(out.join("Movie_av1.mkv"));
        let mut second = EncodingJob::new(dir.join("movie.mkv"));
        second.output_path = Some(out.join("movie_av1.mkv"));
        let mut jobs = vec![first, second];

        make_output_paths_unique(&mut jobs);

        assert_eq!(jobs[0].output_path, Some(out.join("Movie_av1.mkv")));
        assert_eq!(jobs[1].output_path, Some(out.join("movie_av1_2.mkv")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A link that resolves nowhere is not queued under a browse root.
    #[cfg(unix)]
    #[test]
    fn a_dangling_link_under_a_root_is_skipped() {
        let dir = std::env::temp_dir().join(format!("av1c_dangling_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = dir.join("real.mkv");
        std::fs::write(&real, b"v").unwrap();
        std::os::unix::fs::symlink(dir.join("gone.mkv"), dir.join("dangling.mkv")).unwrap();
        let root = dir.canonicalize().unwrap();

        let mut found = Vec::new();
        collect_video_files_within(&dir, &root, &mut found, None);

        assert_eq!(found, vec![real.canonicalize().unwrap()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn language_aliases_cover_both_iso639_2_codes() {
        for (a, b) in [
            ("slo", "slk"),
            ("sk", "slk"),
            ("ice", "isl"),
            ("per", "fas"),
            ("may", "msa"),
            ("hr", "hrv"),
            ("sr", "srp"),
            ("bg", "bul"),
            ("ca", "cat"),
            ("id", "ind"),
            ("nb", "nor"),
            ("nno", "nor"),
        ] {
            assert!(language_matches(a, b), "{a} should match {b}");
        }
        assert!(!language_matches("slk", "slv"));
        assert!(!language_matches("hrv", "srp"));
    }

    #[test]
    fn auto_select_matches_bcp47_region_subtags() {
        let mut job = EncodingJob::new(PathBuf::from("movie.mkv"));
        job.audio_tracks = vec![audio(0, "en-US"), audio(1, "ja-JP")];
        job.subtitle_tracks = vec![subtitle(2, "eng-GB")];
        let tracks = crate::config::TrackPresetConfig {
            preferred_audio_languages: vec!["eng".into()],
            preferred_subtitle_languages: vec!["en".into()],
            select_all_fallback: false,
        };

        auto_select_tracks(&mut job, &tracks, &crate::config::AudioConfig::default());

        assert_eq!(job.track_selection.audio_indices, vec![0]);
        assert_eq!(job.track_selection.subtitle_indices, vec![2]);
    }

    fn awaiting_dv_job(profile: u8) -> EncodingJob {
        let mut job = EncodingJob::new(PathBuf::from(format!("/tmp/p{profile}.mkv")));
        job.metadata = Some(VideoMetadata {
            width: 3840,
            height: 2160,
            hdr_type: HdrType::DolbyVision,
            dv_profile: Some(profile),
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: "hevc".to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 60.0,
        });
        job.status = JobStatus::AwaitingConfig;
        job
    }

    fn apply_dv(jobs: &mut [EncodingJob], mode: DvMode, source_profile: u8) {
        apply_to_remaining(
            jobs,
            &[],
            &[],
            Some(mode),
            Some(source_profile),
            &OutputConfig::default(),
            Encoder::SvtAv1,
            false,
        );
    }

    #[test]
    fn a_profile_8_keep_choice_does_not_reach_a_profile_5_file() {
        let mut jobs = [awaiting_dv_job(5), awaiting_dv_job(8)];
        apply_dv(&mut jobs, DvMode::KeepDolbyVision, 8);
        assert_eq!(jobs[0].dv_mode, Some(DvMode::ToHdr10));
        assert_eq!(jobs[1].dv_mode, Some(DvMode::KeepDolbyVision));
    }

    #[test]
    fn a_profile_5_hdr10_choice_does_not_reach_a_profile_8_file() {
        let mut jobs = [awaiting_dv_job(8), awaiting_dv_job(5)];
        apply_dv(&mut jobs, DvMode::ToHdr10, 5);
        assert_eq!(jobs[0].dv_mode, Some(DvMode::KeepDolbyVision));
        assert_eq!(jobs[1].dv_mode, Some(DvMode::ToHdr10));
    }

    #[test]
    fn a_dv_choice_reaches_files_of_the_same_profile() {
        let mut jobs = [awaiting_dv_job(8)];
        apply_dv(&mut jobs, DvMode::ToHdr10, 8);
        assert_eq!(jobs[0].dv_mode, Some(DvMode::ToHdr10));
    }

    /// A job analysed from `codec_name` and waiting for its tracks.
    fn waiting(path: &str, codec_name: &str) -> EncodingJob {
        let mut job = EncodingJob::new(PathBuf::from(path));
        job.metadata = Some(VideoMetadata {
            width: 1920,
            height: 1080,
            hdr_type: HdrType::Sdr,
            dv_profile: None,
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: codec_name.to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 60.0,
        });
        job.remux_only = codec_name == "av1";
        job.status = JobStatus::AwaitingConfig;
        job.generate_output_path(&OutputConfig::default(), VideoCodec::Av1);
        job
    }

    #[test]
    fn codec_target_names_outputs() {
        let named = |codec, suffix: &str, container: &str| {
            let output = OutputConfig {
                suffix: suffix.to_string(),
                container: container.to_string(),
                ..OutputConfig::default()
            };
            let mut job = EncodingJob::new(PathBuf::from("/tmp/Movie.mov"));
            job.target = Some(codec);
            // The live codec only names jobs without a target.
            job.generate_output_path(&output, VideoCodec::Av1);
            job.output_path.unwrap()
        };
        for (codec, suffix, container, expected) in [
            (VideoCodec::Av1, "_av1", "mkv", "/tmp/Movie_av1.mkv"),
            (VideoCodec::Vvc, "_av1", "mp4", "/tmp/Movie_vvc.mp4"),
            (VideoCodec::Av2, "_av1", "mkv", "/tmp/Movie_av2.ivf"),
            (VideoCodec::Av2, "_custom", "mp4", "/tmp/Movie_custom.ivf"),
        ] {
            assert_eq!(named(codec, suffix, container), PathBuf::from(expected));
        }
    }

    #[test]
    fn codec_target_collisions_are_numbered_and_never_land_on_the_source() {
        let output = OutputConfig {
            suffix: String::new(),
            ..OutputConfig::default()
        };
        let mut source = EncodingJob::new(PathBuf::from("/tmp/Movie.mkv"));
        source.target = Some(VideoCodec::Vvc);
        source.generate_output_path(&output, VideoCodec::Av1);
        assert_eq!(
            source.output_path,
            Some(PathBuf::from("/tmp/Movie_vvc.mkv"))
        );

        let mut jobs = vec![
            waiting("/tmp/av1c-none/Movie.mkv", "h264"),
            waiting("/tmp/av1c-none/Movie.mp4", "h264"),
        ];
        for job in &mut jobs {
            job.retarget(VideoCodec::Av2, &OutputConfig::default(), Encoder::SvtAv1);
        }
        make_output_paths_unique(&mut jobs);
        assert_eq!(
            jobs[1].output_path,
            Some(PathBuf::from("/tmp/av1c-none/Movie_av2_2.ivf"))
        );
    }

    #[test]
    fn codec_consent_does_not_follow_settings() {
        let output = OutputConfig::default();
        let mut job = waiting("/tmp/Movie.mkv", "av1");
        job.status = JobStatus::Ready;
        assert!(job.remux_only);

        for (live, remux, name) in [
            (VideoCodec::Vvc, false, "/tmp/Movie_vvc.mkv"),
            (VideoCodec::Av2, false, "/tmp/Movie_av2.ivf"),
            (VideoCodec::Av1, true, "/tmp/Movie_remux.mkv"),
        ] {
            job.retarget(live, &output, Encoder::SvtAv1);
            assert!(matches!(job.status, JobStatus::AwaitingConfig), "{live:?}");
            assert_eq!(job.target, None, "{live:?}");
            assert_eq!(job.remux_only, remux, "{live:?}");
            assert_eq!(job.output_path, Some(PathBuf::from(name)));
        }
    }

    #[test]
    fn codec_consent_leaves_running_and_finished_jobs_alone() {
        for status in [
            JobStatus::Encoding { progress: 1.0 },
            JobStatus::Verifying,
            JobStatus::Done,
        ] {
            let mut job = waiting("/tmp/Movie.mkv", "h264");
            job.status = status.clone();
            job.retarget(VideoCodec::Vvc, &OutputConfig::default(), Encoder::SvtAv1);
            assert_eq!(job.target, Some(VideoCodec::Av1));
            assert_eq!(job.output_path, Some(PathBuf::from("/tmp/Movie_av1.mkv")));
            assert_eq!(
                std::mem::discriminant(&job.status),
                std::mem::discriminant(&status)
            );
        }
    }

    #[test]
    fn codec_consent_cannot_be_inferred_on_retry() {
        let dir = std::env::temp_dir().join(format!("av1c_consent_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Movie.mkv");
        std::fs::write(&path, b"video").unwrap();
        let identity = SourceIdentity::from_path(&path).unwrap();
        let output = OutputConfig::default();
        let retried = |target, live, named: bool| {
            let mut job = waiting(path.to_str().unwrap(), "h264");
            job.source_identity = Some(identity.clone());
            job.target = target;
            job.output_path = named.then(|| dir.join("Movie_x.mkv"));
            job.status = JobStatus::Error {
                message: String::new(),
            };
            assert!(!job.prepare_retry(&identity, &output, Encoder::SvtAv1, live));
            (matches!(job.status, JobStatus::Ready), job.target)
        };
        let (av1, vvc) = (VideoCodec::Av1, VideoCodec::Vvc);

        assert_eq!(retried(Some(av1), av1, true), (true, Some(av1)));
        assert_eq!(retried(Some(vvc), vvc, true), (true, Some(vvc)));
        // Never confirmed, unbound, or bound to another codec.
        assert_eq!(retried(Some(av1), av1, false), (false, Some(av1)));
        assert_eq!(retried(None, vvc, true), (false, None));
        assert_eq!(retried(Some(av1), vvc, true), (false, None));
        assert_eq!(retried(Some(vvc), av1, true), (false, None));

        // A replaced source needs a new analysis and a new choice.
        let mut replaced = waiting(path.to_str().unwrap(), "h264");
        replaced.target = Some(vvc);
        assert!(replaced.prepare_retry(&identity, &output, Encoder::SvtAv1, vvc));
        assert!(matches!(replaced.status, JobStatus::Analyzing));
        assert_eq!(replaced.target, None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
