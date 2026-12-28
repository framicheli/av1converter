pub mod api;
pub mod client;
pub mod lifecycle;
pub mod server;
pub mod service;
pub mod state;

use crate::analyzer::{self, AnalysisResult, HdrType, is_av1_codec};
use crate::config::{AppConfig, AudioMode, CodecSupport, ProbeStatus, VideoCodec};
use crate::error::AppError;
use crate::i18n::{Msg, t};
use crate::queue::{
    EncodingJob, JobStatus, WorkerJob, WorkerMessage, auto_select_tracks, make_output_paths_unique,
    run_worker,
};
use crate::utils::DependencyStatus;
use state::{DaemonState, EncodeSession, SharedState, lock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// How often the orchestrator wakes up when no analysis result arrives.
const TICK: Duration = Duration::from_millis(250);
/// How long shutdown waits for the worker to acknowledge cancellation.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);
/// How long shutdown waits for in-flight HTTP requests before leaving their
/// threads detached.
const HTTP_JOIN_GRACE: Duration = Duration::from_secs(5);
/// Number of HTTP worker threads.
pub(crate) const SERVER_THREADS: usize = 6;

/// Publish readiness only after the queue and stop mechanism are initialized.
fn publish_listener(
    server: &tiny_http::Server,
    pid_path: &std::path::Path,
    #[cfg(windows)] stop_event: &lifecycle::StopEvent,
) -> Result<std::net::SocketAddr, AppError> {
    let bound = server.server_addr().to_ip().expect("TCP listener");
    #[cfg(windows)]
    let record = format!("{bound}\n{}", stop_event.name());
    #[cfg(not(windows))]
    let record = bound.to_string();
    lifecycle::append_listen(pid_path, &record).map_err(|e| {
        AppError::CommandExecution(format!(
            "Failed to record the listen address in {}: {e}",
            pid_path.display()
        ))
    })?;
    Ok(bound)
}

/// The bare address URL a daemon run reports: the bound address when one is
/// recorded, otherwise the configured one. It never carries the token.
pub fn listen_url(config: &crate::config::AppConfig) -> String {
    listen_url_from(lifecycle::running_listen(), config)
}

fn listen_url_from(
    live: Option<std::net::SocketAddr>,
    config: &crate::config::AppConfig,
) -> String {
    let address = live.map_or_else(|| config.daemon.listen_address(), |bound| bound.to_string());
    format!("http://{address}")
}

/// Stop the prober and kill tracked child processes after a startup failure.
fn abort_startup(shutdown: &Arc<AtomicBool>) {
    shutdown.store(true, Ordering::SeqCst);
    crate::utils::child::kill_all();
}

/// Run the headless daemon: HTTP server + encoding orchestrator.
/// Blocks until SIGINT/SIGTERM.
#[allow(clippy::too_many_lines)]
pub fn run_daemon(mut config: AppConfig, migrate: bool) -> Result<(), AppError> {
    let lang = config.language;
    let encoder_name = config.encoder.ffmpeg_name();
    let deps = state::Capabilities {
        ffmpeg: DependencyStatus::check(),
        vmaf: DependencyStatus::vmaf_available(),
        opus: DependencyStatus::libopus_available(),
        encoder: DependencyStatus::encoder_available(encoder_name),
        codecs: crate::config::CodecSupport::default(),
    };
    if !deps.ffmpeg {
        warn!("ffmpeg or ffprobe was not found on PATH; encoding will fail");
    }
    if config.quality.vmaf_enabled && !deps.vmaf {
        warn!("VMAF is enabled but this FFmpeg build has no libvmaf; verification will fail");
    }
    if config.audio.default_mode == AudioMode::Opus && !deps.opus {
        warn!("Audio is set to Opus but this FFmpeg build has no libopus; encoding will fail");
    }
    if !deps.encoder {
        println!("{} ({encoder_name})", t(lang, Msg::EncoderUnavailable));
        warn!("This FFmpeg build has no {encoder_name}; every encode will fail");
    }

    let listen = config.daemon.listen_address();

    // Plain HTTP: the token and media paths travel unencrypted.
    if config.daemon.refuses_public_bind() {
        return Err(AppError::CommandExecution(
            t(lang, Msg::DaemonPublicHttpRefused).to_string(),
        ));
    }
    if config.daemon.binds_publicly() && config.daemon.browse_root.trim().is_empty() {
        return Err(AppError::CommandExecution(
            t(lang, Msg::BrowseRootRequired).to_string(),
        ));
    }
    if config.daemon.binds_publicly() {
        warn!("Daemon is network-facing over plain HTTP; use HTTPS termination or a trusted LAN");
    }

    let server = Arc::new(server::bind(&listen)?);
    #[cfg(windows)]
    let stop_event = lifecycle::StopEvent::create()
        .map_err(|e| AppError::CommandExecution(format!("Failed to create the stop event: {e}")))?;
    let generate = config.daemon.auth_token.len() < 32;
    if generate {
        config.daemon.auth_token =
            crate::config::DaemonConfig::generate_token().map_err(AppError::Config)?;
    }
    if generate || migrate {
        config.save()?;
    }
    if generate {
        println!("{}", t(lang, Msg::DaemonTokenGenerated));
    }
    let queue_file = lifecycle::queue_file();
    let (mut state, reprobe) = restore_state(config, &queue_file)?;
    state.deps = deps;
    let shared: SharedState = Arc::new(Mutex::new(state));
    let (analysis_tx, analysis_rx) = mpsc::channel::<(u64, Result<AnalysisResult, AppError>)>();
    let (probe_tx, probe_rx) = mpsc::channel::<(u64, String)>();
    let (worker_tx, worker_rx) = mpsc::channel::<WorkerMessage>();
    // One channel for every disc run: the handlers start runs, this loop
    // applies what they report.
    let (disc_tx, disc_rx) = mpsc::channel::<crate::disc::worker::DiscEvent>();

    // One long-lived prober handles every add request, one file at a time. A
    // panic is caught, blamed on the file that caused it, and the next file
    // picked up.
    let shutdown = Arc::new(AtomicBool::new(false));
    lock(&shared).shutting_down = shutdown.clone();
    let analysis_handle = {
        let analysis_tx = analysis_tx.clone();
        let shutdown = shutdown.clone();
        let shared = shared.clone();
        thread::spawn(move || {
            for (id, path) in probe_rx {
                // Shutdown is read under the lock the shutdown path cancels
                // the current flag under.
                let cancel = {
                    let mut state = lock(&shared);
                    if shutdown.load(Ordering::SeqCst) {
                        break;
                    }
                    let Some(cancel) = claim_probe(&mut state, id) else {
                        continue;
                    };
                    cancel
                };
                let _span =
                    crate::queue::worker::job_span(id, std::path::Path::new(&path)).entered();
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    analyzer::analyze(&path, &cancel)
                }))
                .unwrap_or_else(|_| Err(AppError::AnalysisPanicked(path.clone())));
                if analysis_tx.send((id, result)).is_err() {
                    break;
                }
            }
        })
    };

    let handler = {
        let shutdown = shutdown.clone();
        ctrlc::set_handler(move || {
            if shutdown.swap(true, Ordering::SeqCst) {
                // Second signal: kill every tracked ffmpeg/makemkvcon child
                // and exit.
                crate::utils::child::kill_all();
                std::process::exit(1);
            }
        })
        .map_err(|e| AppError::CommandExecution(format!("Failed to set signal handler: {e}")))
    };
    let bound = handler
        .and_then(|()| {
            publish_listener(
                &server,
                &lifecycle::pid_file(),
                #[cfg(windows)]
                &stop_event,
            )
        })
        .inspect_err(|_| abort_startup(&shutdown))?;
    println!("{} http://{bound}", t(lang, Msg::DaemonListening));
    info!("Daemon listening on http://{bound}");
    for request in reprobe {
        if probe_tx.send(request).is_err() {
            warn!("Analysis is not running; reloaded files will stay unanalyzed");
            break;
        }
    }
    let codec_probes = {
        let shared = shared.clone();
        let shutdown = shutdown.clone();
        thread::spawn(move || {
            publish_codec_support(
                &shared,
                DependencyStatus::encoder_available,
                |codec, container| {
                    crate::config::encoder_detect::probe_output(codec, container, &shutdown)
                },
            );
        })
    };
    let server_handles: Vec<_> = (0..SERVER_THREADS)
        .map(|_| {
            let server = server.clone();
            let shared = shared.clone();
            let probe_tx = probe_tx.clone();
            let disc_tx = disc_tx.clone();
            let shutdown = shutdown.clone();
            thread::spawn(move || server::serve(&server, &shared, &probe_tx, &disc_tx, &shutdown))
        })
        .collect();

    // Main orchestrator loop: owns analysis and worker result application.
    let mut last_saved = Vec::new();
    let mut last_save_warning = None;
    let mut disc_was_active = false;
    while !shutdown.load(Ordering::SeqCst) {
        #[cfg(windows)]
        if stop_event.is_signaled() {
            shutdown.store(true, Ordering::SeqCst);
            break;
        }
        match analysis_rx.recv_timeout(TICK) {
            Ok((id, result)) => apply_analysis_result(&shared, id, result),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        while let Ok((id, result)) = analysis_rx.try_recv() {
            apply_analysis_result(&shared, id, result);
        }

        while let Ok(msg) = worker_rx.try_recv() {
            apply_worker_message(&shared, msg);
        }

        while let Ok(event) = disc_rx.try_recv() {
            apply_disc_event(&shared, &probe_tx, event);
        }

        // Deletion runs with the lock released.
        let (released, root) = {
            let mut state = lock(&shared);
            (
                crate::disc::staging::release_finished(&mut state.queue.state.jobs),
                crate::disc::staging::staging_root(&state.config),
            )
        };
        for path in released {
            crate::disc::staging::discard_staged(&root, &path);
        }
        sweep_after_disc_run(
            &shared,
            &mut disc_was_active,
            crate::disc::staging::ACTIVE_RIP_WINDOW,
        );
        maybe_start_session(&shared, &worker_tx);
        persist_queue(
            &shared,
            &queue_file,
            &mut last_saved,
            &mut last_save_warning,
        );
    }

    // Probes and a drive listing wait on ffprobe and makemkvcon; both are
    // cancelled before the HTTP threads are joined.
    {
        let state = lock(&shared);
        state.analysis_cancel.store(true, Ordering::Release);
        state.disc.cancel();
    }

    // HTTP stops accepting once `shutdown` is set, and is joined before the
    // worker handles are taken: an in-flight rip is stored and then cancelled,
    // never spawned after `take()`. A thread still blocked on a stalled client
    // after `HTTP_JOIN_GRACE` is left detached.
    let http_joined = join_within(server_handles, HTTP_JOIN_GRACE);
    if !http_joined {
        warn!("HTTP requests still in flight after the shutdown grace; not waiting for them");
    }

    // Graceful shutdown: cancel any running encode and wait for the worker
    // to kill ffmpeg and acknowledge.
    let cancelling = {
        let state = lock(&shared);
        if let Some(session) = state.session.as_ref().filter(|_| state.encoding_active) {
            session.cancel_flag.store(true, Ordering::Release);
            true
        } else {
            false
        }
    };

    // A rip is waited out the same way; makemkvcon is a child of this
    // process.
    if lock(&shared).disc.active {
        lock(&shared).disc.cancel();
        println!("{}", t(lang, Msg::DaemonShuttingDown));
        let deadline = Instant::now() + SHUTDOWN_GRACE;
        while Instant::now() < deadline && lock(&shared).disc.active {
            match disc_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(event) => apply_disc_event(&shared, &probe_tx, event),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    }
    if cancelling {
        println!("{}", t(lang, Msg::DaemonShuttingDown));
        let deadline = Instant::now() + SHUTDOWN_GRACE;
        while Instant::now() < deadline {
            match worker_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(msg) => {
                    let done = matches!(msg, WorkerMessage::Cancelled | WorkerMessage::Finished);
                    apply_worker_message(&shared, msg);
                    if done {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    if lock(&shared).disc.active {
        warn!("shutdown grace elapsed; killing leftover child processes");
    }
    // Always reap child process groups: analysis-only ffprobe may still be
    // alive, and children run in their own PGID, which a parent exit does not
    // reap.
    crate::utils::child::kill_all();
    let (encode_worker, disc_worker) = {
        let mut state = lock(&shared);
        (state.encode_worker.take(), state.disc_worker.take())
    };
    let worker_handles = encode_worker
        .into_iter()
        .chain(disc_worker)
        .chain([codec_probes])
        .collect();
    if !join_within(worker_handles, SHUTDOWN_GRACE) {
        warn!("encode/disc workers did not finish within the shutdown grace");
    }
    drain_shutdown_channels(&shared, &worker_rx, &disc_rx, &probe_tx);

    // The queue is saved as it stands; the next start settles unfinished jobs
    // with `queue::state::resume`.
    persist_queue(
        &shared,
        &queue_file,
        &mut last_saved,
        &mut last_save_warning,
    );
    // The analyzer owns ffprobe children; kill_all already reaped them.
    // Detached HTTP threads may still hold `probe_tx` clones, and the prober
    // is joined with a grace window.
    drop(probe_tx);
    if !join_within(vec![analysis_handle], HTTP_JOIN_GRACE) {
        warn!("analysis prober still running after shutdown grace; abandoning join");
    }
    crate::utils::remove_scratch_dir_if_empty();
    Ok(())
}

/// Join `handles`, waiting at most `grace` for them to finish. Returns whether
/// every one was joined.
fn join_within(handles: Vec<thread::JoinHandle<()>>, grace: Duration) -> bool {
    let deadline = Instant::now() + grace;
    while Instant::now() < deadline && !handles.iter().all(thread::JoinHandle::is_finished) {
        thread::sleep(Duration::from_millis(50));
    }
    let mut joined = true;
    for handle in handles {
        if handle.is_finished() {
            let _ = handle.join();
        } else {
            joined = false;
        }
    }
    joined
}

/// Sweep orphaned staging directories once `disc.active` has gone false since
/// the last call. The sweep runs with the lock released.
fn sweep_after_disc_run(shared: &SharedState, was_active: &mut bool, min_age: Duration) {
    let snapshot = {
        let state = lock(shared);
        let settled = *was_active && !state.disc.active;
        *was_active = state.disc.active;
        settled.then(|| {
            let staged: Vec<EncodingJob> = state
                .queue
                .state
                .jobs
                .iter()
                .filter(|job| job.temporary)
                .cloned()
                .collect();
            (state.config.clone(), staged)
        })
    };
    if let Some((config, staged)) = snapshot {
        crate::disc::staging::sweep_orphans(&config, &staged, min_age);
    }
}

/// Apply leftover worker/disc messages after join, then settle anything still
/// in flight.
fn drain_shutdown_channels(
    shared: &SharedState,
    worker_rx: &Receiver<WorkerMessage>,
    disc_rx: &Receiver<crate::disc::worker::DiscEvent>,
    probe_tx: &Sender<(u64, String)>,
) {
    while let Ok(msg) = worker_rx.try_recv() {
        apply_worker_message(shared, msg);
    }
    while let Ok(event) = disc_rx.try_recv() {
        apply_disc_event(shared, probe_tx, event);
    }
    if lock(shared).encoding_active {
        apply_worker_message(shared, WorkerMessage::Cancelled);
    }
}

/// Build the starting state from the queue this daemon last wrote. Returns the
/// state to run with, and the reloaded files that were never analyzed, for the
/// caller to hand back to the prober.
fn restore_state(
    config: AppConfig,
    queue_file: &std::path::Path,
) -> Result<(DaemonState, Vec<(u64, String)>), AppError> {
    let root = config.resolved_browse_root().map_err(AppError::Config)?;
    let (mut restored, unreadable_queue) = crate::queue::state::load(queue_file);
    if let Some(root) = root {
        // Missing files resolve through their deepest existing folder.
        let confine = |path: &std::path::Path| {
            api::resolve_through_existing(path).filter(|resolved| resolved.starts_with(&root))
        };
        for job in &mut restored.state.jobs {
            // Staged rips live in the staging directory, outside any browse root.
            let source = if job.temporary {
                Some(job.path.clone())
            } else {
                confine(&job.path)
            };
            let output = job
                .output_path
                .as_ref()
                .and_then(|output| Some(confine(output.parent()?)?.join(output.file_name()?)));
            if source.is_none() || (job.output_path.is_some() && output.is_none()) {
                // The queue API includes paths, so completed history is dropped
                // too when a newly tightened root excludes it.
                job.path = std::path::PathBuf::from("<outside browse_root>");
                job.output_path = None;
                if !job.status.is_terminal() {
                    job.status = JobStatus::Error {
                        message: "Saved job is outside the configured browse root".to_string(),
                    };
                }
            } else if let Some(source) = source {
                // The resolved paths that passed confinement, not the spellings.
                job.path = source;
                if job.output_path.is_some() {
                    job.output_path = output;
                }
            }
        }
    }
    crate::queue::state::resume(&mut restored);
    let restored_jobs = restored.state.jobs.len();

    let reprobe: Vec<(u64, String)> = crate::queue::state::needs_analysis(&restored)
        .into_iter()
        .filter_map(|(index, path)| restored.ids.get(index).map(|&id| (id, path)))
        .collect();

    let mut state = DaemonState::new(config);
    // The settings may have changed while the daemon was stopped.
    let live = state.live_codec();
    for job in &mut restored.state.jobs {
        if job.target != Some(live) {
            job.retarget(live, &state.config.output, state.config.encoder);
        }
    }
    state.queue = state::DaemonQueue::from_persisted(restored);
    state.unreadable_queue = unreadable_queue;
    // A rip cut short by a kill has nothing left tracking its file.
    crate::disc::staging::sweep_orphans(
        &state.config,
        &state.queue.state.jobs,
        crate::disc::staging::ACTIVE_RIP_WINDOW,
    );
    for (id, _) in &reprobe {
        if let Some(job) = state.queue.job_by_id_mut(*id) {
            job.status = JobStatus::Analyzing;
        }
    }
    if restored_jobs > 0 {
        info!(
            "Reloaded {restored_jobs} job(s) from {} ({} to re-analyze)",
            queue_file.display(),
            reprobe.len()
        );
    }
    Ok((state, reprobe))
}

/// The size of a freshly ripped title's file, read outside the state lock.
fn ripped_size(event: &crate::disc::worker::DiscEvent) -> Option<u64> {
    match event {
        crate::disc::worker::DiscEvent::TitleReady { path, .. } => {
            std::fs::metadata(path).ok().map(|m| m.len())
        }
        _ => None,
    }
}

/// Apply one event from a disc run, and hand each extracted file straight to
/// the prober: the drive moves on to the next title while this one is probed.
fn apply_disc_event(
    shared: &SharedState,
    probe_tx: &Sender<(u64, String)>,
    event: crate::disc::worker::DiscEvent,
) {
    use crate::disc::worker::DiscEvent;

    let ripped_size = ripped_size(&event);
    let mut ready = None;
    {
        let mut state = lock(shared);
        let lang = state.config.language;
        match event {
            DiscEvent::TitlesFound(scan) => {
                state.disc.disc_type = scan.disc_type;
                // A scan that settles with zero titles reports as an error.
                if scan.titles.is_empty() {
                    state.disc.error = Some(t(lang, Msg::DiscNoTitles).to_string());
                }
                state.disc.titles = scan.titles;
                state.disc.settle();
            }
            DiscEvent::Ripping { index, progress } => {
                if let Some(id) = state.disc.job_ids.get(index).copied()
                    && let Some(job) = state.queue.job_by_id_mut(id)
                    && matches!(job.status, JobStatus::Ripping { .. })
                {
                    job.status = JobStatus::Ripping { progress };
                }
            }
            DiscEvent::TitleReady { index, path } => {
                if let Some(id) = state.disc.job_ids.get(index).copied()
                    && let Some(job) = state.queue.job_by_id_mut(id)
                    && matches!(job.status, JobStatus::Ripping { .. })
                {
                    job.source_size = ripped_size;
                    if let Some(text) = path.to_str().map(str::to_string) {
                        job.path = path;
                        job.status = JobStatus::Analyzing;
                        ready = Some((id, text));
                    } else {
                        // A path the queue file cannot carry is kept in its
                        // lossy form, which every later save can write.
                        job.path = std::path::PathBuf::from(path.to_string_lossy().into_owned());
                        job.status = JobStatus::Error {
                            message: "File path contains non-UTF-8 characters".to_string(),
                        };
                        state.queue.state.error_count += 1;
                    }
                }
            }
            DiscEvent::Error { index, error } => {
                let message = error.message(lang);
                info!("Disc run stopped: {message}");
                let ids = state.disc.job_ids.clone();
                for (position, id) in ids.into_iter().enumerate() {
                    let failed = position == index;
                    let Some(job) = state.queue.job_by_id_mut(id) else {
                        continue;
                    };
                    if !matches!(job.status, JobStatus::Ripping { .. }) {
                        continue;
                    }
                    job.status = if failed {
                        JobStatus::Error {
                            message: message.clone(),
                        }
                    } else {
                        JobStatus::Skipped {
                            reason: message.clone(),
                        }
                    };
                    if failed {
                        state.queue.state.error_count += 1;
                    } else {
                        state.queue.state.skipped_count += 1;
                    }
                }
                state.disc.error = Some(message);
                state.disc.settle();
            }
            DiscEvent::Cancelled => {
                let ids = state.disc.job_ids.clone();
                for id in ids {
                    if let Some(job) = state.queue.job_by_id_mut(id)
                        && matches!(job.status, JobStatus::Ripping { .. })
                    {
                        job.status = JobStatus::Skipped {
                            reason: "Cancelled".to_string(),
                        };
                        state.queue.state.count_cancelled(1);
                    }
                }
                state.disc.settle();
            }
            DiscEvent::Finished => state.disc.settle(),
        }
    }

    if let Some((id, path)) = ready
        && probe_tx.send((id, path)).is_err()
    {
        let mut state = lock(shared);
        if let Some(job) = state.queue.job_by_id_mut(id) {
            job.status = JobStatus::Error {
                message: "Analysis is not running".to_string(),
            };
        }
        state.queue.state.error_count += 1;
    }
}

/// Write the queue out if its serialized form changed since the last write.
/// The only save call site: handlers and worker messages mutate the queue
/// behind the mutex without saving. `JobStatus::Encoding` does not persist its
/// percentage, and a running encode does not churn the file.
///
/// The comparison re-serializes the queue once per tick.
fn persist_queue(
    shared: &SharedState,
    path: &std::path::Path,
    last_saved: &mut Vec<u8>,
    last_warning: &mut Option<Instant>,
) {
    let json = {
        let state = lock(shared);
        let snapshot = state.queue.as_persistable();
        match serde_json::to_vec_pretty(&snapshot) {
            Ok(json) => json,
            Err(e) => {
                if last_warning.is_none_or(|at| at.elapsed() >= Duration::from_mins(1)) {
                    warn!("The queue cannot be written: {e}");
                    *last_warning = Some(Instant::now());
                }
                return;
            }
        }
    };
    if json == *last_saved {
        return;
    }
    match crate::queue::state::save_serialized(path, &json) {
        Ok(()) => {
            *last_saved = json;
            *last_warning = None;
        }
        // Retried every tick, but logged only once per outage.
        Err(e) => {
            if last_warning.is_none_or(|at| at.elapsed() >= Duration::from_mins(1)) {
                warn!("Could not save the queue to {}: {e}", path.display());
                *last_warning = Some(Instant::now());
            }
        }
    }
}

/// Install a fresh analysis cancel flag for probing job `id`, or `None` when
/// the job was removed or no longer awaits analysis.
fn claim_probe(state: &mut DaemonState, id: u64) -> Option<Arc<AtomicBool>> {
    if !state
        .queue
        .job_by_id(id)
        .is_some_and(|job| job.status.awaits_analysis())
    {
        return None;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    state.analysis_cancel = cancel.clone();
    Some(cancel)
}

/// Queue new files and hand them to the prober.
///
/// Returns `(added, duplicates, filtered)` where `filtered` covers paths
/// rejected for reasons other than already being queued (e.g. outside the
/// live browse root).
fn add_paths(
    shared: &SharedState,
    probe_tx: &Sender<(u64, String)>,
    paths: Vec<std::path::PathBuf>,
    browse_root: &str,
) -> (usize, usize, usize) {
    let mut added: usize = 0;
    let mut duplicates: usize = 0;
    let mut filtered: usize = 0;
    let mut to_analyze: Vec<(u64, String)> = Vec::new();
    let requested = paths.len();

    // Canonicalization and identity reads touch the filesystem and run with
    // no lock held. Under the lock we also compare filesystem identities so
    // two spellings of the same inode cannot both queue.
    let queued_paths: Vec<std::path::PathBuf> = lock(shared)
        .queue
        .jobs_with_ids()
        .filter(|(_, job)| !job.status.is_terminal())
        .map(|(_, job)| job.path.clone())
        .collect();
    let mut existing: std::collections::HashSet<std::path::PathBuf> = queued_paths
        .iter()
        .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
        .collect();
    let mut existing_ids: std::collections::HashSet<crate::queue::SourceIdentity> = queued_paths
        .iter()
        .filter_map(|path| crate::queue::SourceIdentity::from_path(path).ok())
        .collect();
    let canonical_paths: Vec<(
        std::path::PathBuf,
        std::path::PathBuf,
        Option<crate::queue::SourceIdentity>,
    )> = paths
        .into_iter()
        .map(|path| {
            let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
            let identity = crate::queue::SourceIdentity::from_path(&canonical).ok();
            (canonical, path, identity)
        })
        .collect();

    {
        let mut state = lock(shared);
        if state
            .shutting_down
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return (0, 0, requested);
        }
        state.queue.state.reset_session_if_finished();
        for (_, job) in state
            .queue
            .jobs_with_ids()
            .filter(|(_, job)| !job.status.is_terminal())
        {
            if !queued_paths.contains(&job.path) {
                existing.insert(job.path.clone());
                if let Ok(identity) = crate::queue::SourceIdentity::from_path(&job.path) {
                    existing_ids.insert(identity);
                }
            }
        }

        // `paths` were confined against `browse_root`. A live root that differs
        // was stored resolved by the settings API and is compared by prefix.
        let live_root = std::path::PathBuf::from(&state.config.daemon.browse_root);
        let root_changed = state.config.daemon.browse_root != browse_root;

        for (canonical, path, identity) in canonical_paths {
            if root_changed
                && !live_root.as_os_str().is_empty()
                && !canonical.starts_with(&live_root)
            {
                filtered += 1;
                continue;
            }
            let path_dup = !existing.insert(canonical);
            let id_dup = identity
                .as_ref()
                .is_some_and(|id| !existing_ids.insert(id.clone()));
            if path_dup || id_dup {
                duplicates += 1;
                continue;
            }
            let mut job = EncodingJob::new(path);
            if let Some(p) = job.path.to_str() {
                let p = p.to_string();
                job.status = JobStatus::Analyzing;
                let id = state.queue.push(job);
                to_analyze.push((id, p));
            } else {
                job.status = JobStatus::Error {
                    message: "File path contains non-UTF-8 characters".to_string(),
                };
                state.queue.state.error_count += 1;
                state.queue.push(job);
            }
            added += 1;
        }
    }

    let rejected = send_to_prober(shared, probe_tx, to_analyze);
    (added - rejected, duplicates, filtered + rejected)
}

/// Hand `requests` to the prober. A dead prober is reported on the jobs
/// themselves; they leave the non-terminal `Analyzing` state, which blocks
/// re-adds of the same file. Returns how many jobs failed that way.
fn send_to_prober(
    shared: &SharedState,
    probe_tx: &Sender<(u64, String)>,
    requests: Vec<(u64, String)>,
) -> usize {
    let orphaned: Vec<u64> = requests
        .into_iter()
        .filter_map(|request| probe_tx.send(request).err())
        .map(|unsent| unsent.0.0)
        .collect();
    if orphaned.is_empty() {
        return 0;
    }
    warn!(
        "Analysis is not running; {} file(s) rejected",
        orphaned.len()
    );
    let mut state = lock(shared);
    for &id in &orphaned {
        if let Some(job) = state.queue.job_by_id_mut(id) {
            job.status = JobStatus::Error {
                message: "Analysis is not running".to_string(),
            };
            state.queue.state.error_count += 1;
        }
    }
    orphaned.len()
}

/// Apply the probe result and prepare the job for track confirmation.
fn apply_analysis_result(shared: &SharedState, id: u64, result: Result<AnalysisResult, AppError>) {
    let mut state = lock(shared);
    let output_config = state.config.output.clone();
    let track_config = state.config.tracks.clone();
    let audio_config = state.config.audio.clone();
    let encoder = state.config.encoder;
    let live = state.live_codec();
    let lang = state.config.language;
    let shutting_down = state.shutting_down.load(Ordering::SeqCst);

    // The job may have been removed while analysis was running
    let Some(job) = state.queue.job_by_id_mut(id) else {
        return;
    };
    if !job.status.awaits_analysis() {
        return;
    }

    match result {
        Ok(analysis) => {
            let is_av1 = is_av1_codec(&analysis.metadata.codec_name);
            let hdr_type = analysis.metadata.hdr_type;
            let dv_profile = analysis.metadata.dv_profile;
            job.source_size = Some(analysis.source_identity.size_bytes());
            job.source_identity = Some(analysis.source_identity);
            job.metadata = Some(analysis.metadata);
            job.audio_tracks = analysis.audio_tracks;
            job.subtitle_tracks = analysis.subtitle_tracks;
            if live.is_experimental() {
                job.target = None;
            }
            job.remux_only = is_av1 && live == VideoCodec::Av1;
            auto_select_tracks(job, &track_config, &audio_config);
            job.generate_output_path(&output_config, live);
            if job.temporary && job.output_path.is_none() {
                job.status = JobStatus::Error {
                    message: crate::disc::DiscError::NoDestination.message(lang),
                };
                state.queue.state.error_count += 1;
                return;
            }
            if !job.remux_only && hdr_type == HdrType::DolbyVision {
                job.dv_mode = Some(crate::queue::job::resolved_dv_mode(encoder, dv_profile));
            }
            job.status = JobStatus::AwaitingConfig;
            info!("Analyzed {}", job.path.display());
            make_output_paths_unique(&mut state.queue.state.jobs);
        }
        // A daemon stop leaves the job analysing; `queue::state::resume`
        // probes it again on the next start.
        Err(AppError::Cancelled) if shutting_down => {}
        Err(AppError::Cancelled) => {
            job.status = JobStatus::Skipped {
                reason: "Cancelled".to_string(),
            };
            state.queue.state.count_cancelled(1);
        }
        Err(e) => {
            job.status = JobStatus::Error {
                message: e.message(lang),
            };
            state.queue.state.error_count += 1;
        }
    }
}

/// Probe every experimental output once and publish each result. `listed` says
/// whether this `FFmpeg` build has an encoder; only those are sampled.
fn publish_codec_support(
    shared: &SharedState,
    listed: impl Fn(&str) -> bool,
    probe: impl Fn(VideoCodec, &str) -> ProbeStatus,
) {
    for (codec, container) in CodecSupport::OUTPUTS {
        let encoder = match codec {
            VideoCodec::Av1 => continue,
            VideoCodec::Vvc => "libvvenc",
            VideoCodec::Av2 => "libsvtav2",
        };
        let status = if listed(encoder) {
            probe(codec, container)
        } else {
            ProbeStatus::MissingEncoder
        };
        info!("{} in {container}: {status:?}", codec.display_name());
        lock(shared).deps.codecs.set(codec, container, status);
    }
}

/// Start a new encode session if idle and jobs are ready.
#[allow(clippy::too_many_lines)]
fn maybe_start_session(shared: &SharedState, worker_tx: &Sender<WorkerMessage>) {
    let mut state = lock(shared);
    if state.encoding_active {
        return;
    }

    let output_config = state.config.output.clone();
    let audio_config = state.config.audio.clone();
    let mut job_ids: Vec<u64> = Vec::new();
    let mut worker_jobs: Vec<WorkerJob> = Vec::new();
    let mut without_destination: Vec<u64> = Vec::new();
    let mut refused: Vec<(u64, String)> = Vec::new();
    let live = state.live_codec();
    for (id, job) in state.queue.jobs_with_ids() {
        if !matches!(job.status, JobStatus::Ready) || job.target != Some(live) {
            continue;
        }
        let Some(metadata) = job.metadata.clone() else {
            continue;
        };
        let Some(source_identity) = job.source_identity.clone() else {
            continue;
        };
        // A ripped file has no next-to-the-source fallback: that is the staging
        // directory.
        let output = job.output_path.clone().or_else(|| {
            let mut unnamed = job.clone();
            unnamed.generate_output_path(&output_config, live);
            unnamed.output_path
        });
        let Some(output) = output else {
            without_destination.push(id);
            continue;
        };
        let container = output.extension().unwrap_or_default().to_string_lossy();
        if state.deps.codecs.status(live, &container) == ProbeStatus::Checking {
            continue;
        }
        if let Some(refusal) = state.output_refusal(live, &container) {
            refused.push((id, refusal));
            continue;
        }
        let selected_subs = crate::tracks::selected_subtitles(
            &job.subtitle_tracks,
            &job.track_selection.subtitle_indices,
        );
        worker_jobs.push(WorkerJob {
            index: worker_jobs.len(),
            subtitle_codecs: crate::tracks::subtitle_codecs_for(&output, &selected_subs),
            tracks: crate::tracks::OutputTracks {
                external_subtitles: selected_subs
                    .iter()
                    .filter(|track| track.external.is_some())
                    .cloned()
                    .collect(),
                ..job
                    .track_selection
                    .resolve_for(&job.audio_tracks, &audio_config, &output)
            },
            input: job.path.clone(),
            disc_rip: job.temporary,
            codec: live,
            output,
            source_identity,
            metadata,
            dv_mode: job.dv_mode.unwrap_or_default(),
            remux_only: job.remux_only,
        });
        job_ids.push(id);
        break;
    }

    let lang = state.config.language;
    let homeless = without_destination
        .into_iter()
        .map(|id| (id, crate::disc::DiscError::NoDestination.message(lang)));
    for (id, message) in homeless.chain(refused) {
        if let Some(job) = state.queue.job_by_id_mut(id) {
            job.status = JobStatus::Error { message };
            state.queue.state.error_count += 1;
        }
    }

    if worker_jobs.is_empty() {
        return;
    }
    info!("Starting encode session with one job");

    let ready = state
        .queue
        .state
        .jobs
        .iter()
        .filter(|job| matches!(job.status, JobStatus::Ready))
        .count();
    state.queue.state.total_jobs_to_encode = state.queue.state.encoding_progress_done + ready;
    // The elapsed clock counts encoding time only; the idle gap since the
    // last session ended is shifted out of it.
    let now = Instant::now();
    match (state.queue.state.start_time, state.queue.state.end_time) {
        (Some(start), Some(end)) => {
            state.queue.state.start_time = Some(start + now.duration_since(end));
        }
        (None, _) => state.queue.state.start_time = Some(now),
        (Some(_), None) => {}
    }
    state.queue.state.end_time = None;
    if let Some(&id) = job_ids.first() {
        if let Some(index) = state.queue.index_of(id) {
            state.queue.state.current_job_index = index;
        }
        if let Some(job) = state.queue.job_by_id_mut(id) {
            job.status = JobStatus::Encoding { progress: 0.0 };
        }
    }

    let cancel_flag = Arc::new(AtomicBool::new(false));
    state.session = Some(EncodeSession {
        job_ids,
        cancel_flag: cancel_flag.clone(),
    });
    state.encoding_active = true;

    let config = state.config.clone();
    let tx = worker_tx.clone();
    state.encode_worker = Some(thread::spawn(move || {
        // `run_worker` catches a panic per job; this covers one outside any
        // job. The channel never reports it: this daemon holds its own sender
        // alive, and a dead worker stops talking without disconnecting.
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_worker(worker_jobs, &config, &cancel_flag, &tx);
        }))
        .is_err()
        {
            warn!("Encode worker panicked; ending the session");
            let _ = tx.send(WorkerMessage::Cancelled);
        }
    }));
}

/// Apply one worker message, translating its session-local index to a stable
/// job id.
#[allow(clippy::too_many_lines)]
fn apply_worker_message(shared: &SharedState, msg: WorkerMessage) {
    let mut state = lock(shared);
    let Some(session_ids) = state.session.as_ref().map(|s| s.job_ids.clone()) else {
        return; // Late message from an already-finished session
    };
    let id_for = |idx: usize| session_ids.get(idx).copied();

    let mut pending_size: Option<(u64, std::path::PathBuf)> = None;
    match msg {
        WorkerMessage::Progress(idx, progress) => {
            if let Some(id) = id_for(idx) {
                if let Some(index) = state.queue.index_of(id) {
                    state.queue.state.current_job_index = index;
                }
                if let Some(job) = state.queue.job_by_id_mut(id)
                    && matches!(
                        job.status,
                        JobStatus::Encoding { .. }
                            | JobStatus::Searching { .. }
                            | JobStatus::Verifying
                    )
                {
                    job.status = JobStatus::Encoding { progress };
                }
            }
        }
        WorkerMessage::Verifying(idx) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.status = JobStatus::Verifying;
            }
        }
        WorkerMessage::Searching(idx, progress) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id))
                && matches!(
                    job.status,
                    JobStatus::Encoding { .. } | JobStatus::Searching { .. }
                )
            {
                job.status = JobStatus::Searching { progress };
            }
        }
        WorkerMessage::Crf(idx, value) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.crf = Some(value);
            }
        }
        WorkerMessage::Done(idx) => {
            pending_size = finish_job(&mut state, id_for(idx), JobStatus::Done);
        }
        WorkerMessage::DoneWithVmaf(idx, score) => {
            pending_size = finish_job(&mut state, id_for(idx), JobStatus::DoneWithVmaf { score });
        }
        WorkerMessage::DoneVmafFailed(idx, reason) => {
            pending_size = finish_job(
                &mut state,
                id_for(idx),
                JobStatus::DoneVmafFailed { reason },
            );
        }
        WorkerMessage::QualityWarning(idx, vmaf, min_score, threshold) => {
            pending_size = finish_job(
                &mut state,
                id_for(idx),
                JobStatus::QualityWarning {
                    vmaf,
                    min_score,
                    threshold,
                },
            );
        }
        WorkerMessage::Error(idx, message) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.status = JobStatus::Error { message };
                state.queue.state.error_count += 1;
                state.queue.state.encoding_progress_done += 1;
            }
        }
        WorkerMessage::SourceDeleted(idx) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.source_deleted = true;
            }
        }
        WorkerMessage::SourceKeptLowVmaf(idx, vmaf) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.source_kept_vmaf = Some(vmaf);
            }
        }
        WorkerMessage::SourceKept(idx, reason) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.source_kept_reason = Some(reason);
            }
        }
        WorkerMessage::Picture(idx, filter) => {
            if let Some(job) = id_for(idx).and_then(|id| state.queue.job_by_id_mut(id)) {
                job.set_picture(filter);
            }
        }
        // A daemon stop leaves session jobs as they are; `queue::state::resume`
        // settles them on the next start.
        WorkerMessage::Cancelled if state.shutting_down.load(Ordering::SeqCst) => {}
        WorkerMessage::Cancelled => {
            for &id in &session_ids {
                if let Some(job) = state.queue.job_by_id_mut(id)
                    && !job.status.is_terminal()
                {
                    job.status = JobStatus::Skipped {
                        reason: "Cancelled".to_string(),
                    };
                    state.queue.state.count_cancelled(1);
                    // A cancelled job counts as done for the session.
                    state.queue.state.encoding_progress_done += 1;
                }
            }
        }
        WorkerMessage::Finished => {}
    }

    // Session over when every job in it reached a terminal state
    let all_done = session_ids.iter().all(|&id| {
        state
            .queue
            .job_by_id(id)
            .is_none_or(|job| job.status.is_terminal())
    });
    let encode_worker = if all_done {
        state.encoding_active = false;
        state.session = None;
        // Set on every session end, not only a fully settled queue.
        state.queue.state.end_time = Some(Instant::now());
        info!("Encode job finished");
        state.encode_worker.take()
    } else {
        None
    };
    drop(state);

    if let Some((id, path)) = pending_size {
        let size = std::fs::metadata(&path).ok().map(|m| m.len());
        if let Some(job) = lock(shared).queue.job_by_id_mut(id) {
            job.output_size = size;
        }
    }
    if let Some(handle) = encode_worker {
        let _ = handle.join();
    }
}

/// Mark a session job as successfully finished. Returns `(id, path)` so the
/// caller can `metadata` the output without holding the daemon mutex.
fn finish_job(
    state: &mut DaemonState,
    id: Option<u64>,
    status: JobStatus,
) -> Option<(u64, std::path::PathBuf)> {
    let id = id?;
    let job = state.queue.job_by_id_mut(id)?;
    let output_path = job.output_path.clone();
    job.status = status;
    state.queue.state.converted_count += 1;
    state.queue.state.encoding_progress_done += 1;
    output_path.map(|path| (id, path))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The reported address is the bare bind address, and never carries the
    /// access token or a token fragment.
    #[test]
    fn the_reported_address_never_carries_the_token() {
        let mut config = AppConfig::default();
        config.daemon.auth_token = "0123456789abcdef0123456789abcdef".to_string();
        config.daemon.bind_address = "0.0.0.0".to_string();
        let url = listen_url_from(None, &config);
        assert_eq!(url, "http://0.0.0.0:8399");
        assert!(!url.contains(&config.daemon.auth_token));
        assert!(!url.contains("#token="));
    }

    /// A live bound address wins over the address the config file holds.
    #[test]
    fn a_live_bound_address_wins_over_the_edited_config() {
        let mut config = AppConfig::default();
        config.daemon.bind_address = "192.168.1.10".to_string();
        let v4: std::net::SocketAddr = "127.0.0.1:8399".parse().unwrap();
        assert_eq!(listen_url_from(Some(v4), &config), "http://127.0.0.1:8399");
        let v6: std::net::SocketAddr = "[::1]:8399".parse().unwrap();
        assert_eq!(listen_url_from(Some(v6), &config), "http://[::1]:8399");
    }

    /// The snapshot's queue state, as the attached TUI reads it.
    fn queue_state_of(shared: &SharedState) -> crate::queue::QueueState {
        let body = api::snapshot_wait(
            shared,
            None,
            std::time::Duration::ZERO,
            std::time::Duration::ZERO,
        );
        crate::daemon::client::parse_snapshot(body)
            .expect("a snapshot")
            .queue_state()
            .0
    }

    /// A ripped file whose name is not UTF-8 does not stop the queue from
    /// being saved.
    #[cfg(unix)]
    #[test]
    fn a_non_utf8_ripped_path_still_lets_the_queue_be_saved() {
        use std::os::unix::ffi::OsStringExt;

        let shared: SharedState = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (probe_tx, _probe_rx) = mpsc::channel();
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("Title 0"));
            job.status = JobStatus::Ripping { progress: 0.0 };
            job.temporary = true;
            let id = state.queue.push(job);
            state.disc.job_ids = vec![id];
            state.disc.active = true;
            id
        };

        apply_disc_event(
            &shared,
            &probe_tx,
            crate::disc::worker::DiscEvent::TitleReady {
                index: 0,
                path: std::path::PathBuf::from(std::ffi::OsString::from_vec(vec![0xff])),
            },
        );

        let state = lock(&shared);
        assert!(matches!(
            state.queue.job_by_id(id).unwrap().status,
            JobStatus::Error { .. }
        ));
        let snapshot = state.queue.as_persistable();
        assert!(
            serde_json::to_vec_pretty(&snapshot).is_ok(),
            "the queue must stay writable"
        );
    }

    /// A shutdown leaves a running rip as it is, for `resume` to settle.
    #[test]
    fn a_shutdown_leaves_a_running_rip_for_the_next_start() {
        let shared: SharedState = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (probe_tx, _probe_rx) = mpsc::channel();
        let (_worker_tx, worker_rx) = mpsc::channel();
        let (_disc_tx, disc_rx) = mpsc::channel();
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("Title 0"));
            job.status = JobStatus::Ripping { progress: 40.0 };
            job.temporary = true;
            let id = state.queue.push(job);
            state.disc.job_ids = vec![id];
            state.disc.active = true;
            id
        };

        drain_shutdown_channels(&shared, &worker_rx, &disc_rx, &probe_tx);

        let state = lock(&shared);
        let job = state.queue.job_by_id(id).unwrap();
        let JobStatus::Ripping { progress } = job.status else {
            panic!("a rip stays a rip across a shutdown");
        };
        assert!((progress - 40.0).abs() < f64::EPSILON);
        assert!(job.temporary);
        assert_eq!(state.queue.state.cancelled_count, 0);
    }

    /// A listen address already in use fails startup.
    #[test]
    fn a_busy_address_fails_startup() {
        let held = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let busy = held.local_addr().unwrap().to_string();
        let Err(refused) = server::bind(&busy) else {
            panic!("a busy address must not bind");
        };

        assert!(matches!(refused, AppError::CommandExecution(_)));
    }

    /// A bound address that cannot be recorded fails startup instead of
    /// leaving the parent without a port to read.
    #[test]
    fn an_unrecordable_listen_address_fails_startup() {
        let dir = std::env::temp_dir().join(format!("av1c_record_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let missing = dir.join("daemon.pid");

        let server = server::bind("127.0.0.1:0").unwrap();
        #[cfg(windows)]
        let event = lifecycle::StopEvent::create().unwrap();
        let publish = || {
            publish_listener(
                &server,
                &missing,
                #[cfg(windows)]
                &event,
            )
        };
        let Err(refused) = publish() else {
            panic!("an unrecordable address must not start");
        };

        assert!(matches!(refused, AppError::CommandExecution(_)));

        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&missing, format!("{}", std::process::id())).unwrap();
        let Ok(bound) = publish() else {
            panic!("a free address with a writable PID file starts");
        };
        assert_eq!(bound, server.server_addr().to_ip().unwrap());
        let recorded = std::fs::read_to_string(&missing).unwrap();
        #[cfg(windows)]
        assert_eq!(recorded.lines().nth(2), Some(event.name()));
        assert_eq!(
            recorded.lines().nth(1).unwrap(),
            server.server_addr().to_ip().unwrap().to_string()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A failed startup kills the children the prober already spawned.
    #[test]
    fn a_failed_startup_kills_tracked_children() {
        // The kill reaches every child of the process, so the test runs in one
        // of its own.
        const OWN_PROCESS: &str = "AV1C_TEST_OWN_PROCESS";
        if std::env::var_os(OWN_PROCESS).is_none() {
            let name = "daemon::tests::a_failed_startup_kills_tracked_children";
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name])
                .env(OWN_PROCESS, "1")
                .output()
                .unwrap();
            let printed = String::from_utf8_lossy(&run.stdout);
            assert!(run.status.success(), "{printed}");
            assert!(printed.contains("1 passed"), "{printed}");
            return;
        }
        let mut command = std::process::Command::new("sleep");
        command.arg("30");
        let Ok((mut child, guard)) = crate::utils::child::spawn(&mut command) else {
            eprintln!("skipping: sleep is not available");
            return;
        };
        let shutdown = Arc::new(AtomicBool::new(false));

        abort_startup(&shutdown);

        assert!(shutdown.load(Ordering::SeqCst));
        let mut exit = None;
        for _ in 0..100 {
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit = Some(status);
                    break;
                }
                _ => thread::sleep(Duration::from_millis(20)),
            }
        }
        let killed = exit.is_some();
        let _ = child.kill();
        let _ = child.wait();
        drop(guard);
        assert!(killed, "the sleeping child outlived the failed startup");
    }

    /// The CRF search progress and each encode's CRF reach the queue the
    /// attached TUI reads, and a redone encode after VMAF goes back to
    /// encoding.
    #[test]
    fn the_crf_search_and_redone_encode_reach_the_queue() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(std::path::PathBuf::from("film.mkv"));
        job.status = JobStatus::Encoding { progress: 0.0 };
        let id = state.queue.push(job);
        state.session = Some(EncodeSession {
            job_ids: vec![id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;
        let shared = Arc::new(Mutex::new(state));

        apply_worker_message(&shared, WorkerMessage::Searching(0, 40.0));
        let queue = queue_state_of(&shared);
        assert!(matches!(
            queue.jobs[0].status,
            JobStatus::Searching { progress } if (progress - 40.0).abs() < f64::EPSILON
        ));

        apply_worker_message(&shared, WorkerMessage::Crf(0, 30));
        apply_worker_message(&shared, WorkerMessage::Progress(0, 10.0));
        apply_worker_message(&shared, WorkerMessage::Verifying(0));
        apply_worker_message(&shared, WorkerMessage::Crf(0, 26));
        apply_worker_message(&shared, WorkerMessage::Progress(0, 3.0));

        let queue = queue_state_of(&shared);
        assert_eq!(queue.jobs[0].crf, Some(26));
        assert!(matches!(
            queue.jobs[0].status,
            JobStatus::Encoding { progress } if (progress - 3.0).abs() < f64::EPSILON
        ));
    }

    /// A late search report does not reopen a job that already finished.
    #[test]
    fn a_search_report_leaves_a_finished_job_alone() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(std::path::PathBuf::from("film.mkv"));
        job.status = JobStatus::Done;
        let id = state.queue.push(job);
        state.session = Some(EncodeSession {
            job_ids: vec![id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        let shared = Arc::new(Mutex::new(state));

        apply_worker_message(&shared, WorkerMessage::Searching(0, 10.0));
        apply_worker_message(&shared, WorkerMessage::Progress(0, 10.0));

        assert!(matches!(
            lock(&shared).queue.state.jobs[0].status,
            JobStatus::Done
        ));
    }

    /// The detected crop and deinterlace reach the job and the queue the
    /// attached TUI reads; a later encode that applies none clears them.
    #[test]
    fn the_picture_processing_reaches_the_queue() {
        use crate::analyzer::picture::{Crop, FieldTreatment, PictureFilter};
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(std::path::PathBuf::from("dvd.mkv"));
        job.status = JobStatus::Encoding { progress: 0.0 };
        let id = state.queue.push(job);
        state.session = Some(EncodeSession {
            job_ids: vec![id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;
        let shared = Arc::new(Mutex::new(state));
        let filter = PictureFilter {
            crop: Some(Crop {
                width: 704,
                height: 480,
                x: 8,
                y: 0,
            }),
            fields: FieldTreatment::InverseTelecine,
        };

        apply_worker_message(&shared, WorkerMessage::Picture(0, filter));

        assert_eq!(lock(&shared).queue.state.jobs[0].picture, Some(filter));
        let queue = queue_state_of(&shared);
        assert_eq!(queue.jobs[0].picture, Some(filter));

        apply_worker_message(&shared, WorkerMessage::Picture(0, PictureFilter::default()));

        assert_eq!(lock(&shared).queue.state.jobs[0].picture, None);
        assert_eq!(queue_state_of(&shared).jobs[0].picture, None);
    }

    /// A kept source with a reason reaches the queue the attached TUI reads.
    #[test]
    fn a_kept_source_reason_reaches_the_queue() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut job = EncodingJob::new(std::path::PathBuf::from("kept.mkv"));
        job.status = JobStatus::Encoding { progress: 90.0 };
        let id = state.queue.push(job);
        state.session = Some(EncodeSession {
            job_ids: vec![id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;
        let shared = Arc::new(Mutex::new(state));

        apply_worker_message(
            &shared,
            WorkerMessage::SourceKept(0, crate::encoder::KeepReason::Symlink),
        );

        assert_eq!(
            lock(&shared).queue.state.jobs[0].source_kept_reason,
            Some(crate::encoder::KeepReason::Symlink)
        );
        assert_eq!(
            queue_state_of(&shared).jobs[0].source_kept_reason,
            Some(crate::encoder::KeepReason::Symlink)
        );
    }

    /// Run one ready fixture through the daemon worker and its normal result handling.
    pub(crate) fn encode_fixture(shared: &SharedState) -> EncodingJob {
        let (tx, rx) = mpsc::channel();
        maybe_start_session(shared, &tx);
        assert!(lock(shared).encoding_active);
        let deadline = Instant::now() + std::time::Duration::from_secs(300);
        while lock(shared).encoding_active {
            let msg = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
            apply_worker_message(shared, msg);
        }
        queue_state_of(shared).jobs.remove(0)
    }

    #[test]
    fn a_finished_job_leaves_the_run_open_for_the_next_ready_job() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut active = EncodingJob::new(std::path::PathBuf::from("active.mkv"));
        active.status = JobStatus::Encoding { progress: 50.0 };
        let output = std::env::temp_dir().join(format!("av1c_size_{}", std::process::id()));
        std::fs::write(&output, b"encoded").unwrap();
        active.output_path = Some(output.clone());
        let active_id = state.queue.push(active);
        let mut waiting = EncodingJob::new(std::path::PathBuf::from("waiting.mkv"));
        waiting.status = JobStatus::Ready;
        state.queue.push(waiting);
        state.queue.state.total_jobs_to_encode = 2;
        state.session = Some(EncodeSession {
            job_ids: vec![active_id],
            cancel_flag: Arc::new(AtomicBool::new(false)),
        });
        state.encoding_active = true;
        let shared = Arc::new(Mutex::new(state));

        apply_worker_message(&shared, WorkerMessage::Done(0));
        std::fs::remove_file(output).unwrap();
        assert_eq!(queue_state_of(&shared).jobs[0].output_size, Some(7));

        let state = lock(&shared);
        assert!(!state.encoding_active);
        // The pause marker is set; the next session start clears it and
        // subtracts the gap from the elapsed clock.
        assert!(state.queue.state.end_time.is_some());
        assert_eq!(state.queue.state.encoding_progress_done, 1);
        assert!(matches!(state.queue.state.jobs[1].status, JobStatus::Ready));
    }

    /// The TUI reads `current_job_index` from the moment a session
    /// starts, before the first progress line arrives.
    #[test]
    fn a_started_session_points_current_job_at_the_encoding_job() {
        let dir = std::env::temp_dir().join(format!("av1c_session_start_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("ready.mkv");
        std::fs::write(&source, b"source").unwrap();

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (worker_tx, _worker_rx) = mpsc::channel();
        {
            let mut state = lock(&shared);
            let mut done = EncodingJob::new(std::path::PathBuf::from("done.mkv"));
            done.status = JobStatus::Done;
            state.queue.push(done);
            let mut ready = EncodingJob::new(source);
            ready.status = JobStatus::Ready;
            ready.metadata = Some(crate::analyzer::VideoMetadata {
                width: 1920,
                height: 1080,
                hdr_type: crate::analyzer::HdrType::Sdr,
                dv_profile: None,
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "hevc".to_string(),
                frame_rate_num: 24,
                frame_rate_den: 1,
                duration_secs: 1.0,
            });
            // An identity taken from the directory does not match the file;
            // the worker thread reports an error at once.
            ready.source_identity = Some(crate::queue::SourceIdentity::from_metadata(
                &std::fs::metadata(&dir).unwrap(),
            ));
            state.queue.push(ready);
        }

        maybe_start_session(&shared, &worker_tx);

        let state = lock(&shared);
        assert!(state.encoding_active);
        assert_eq!(state.queue.state.current_job_index, 1);
        assert!(matches!(
            state.queue.state.jobs[1].status,
            JobStatus::Encoding { .. }
        ));
        drop(state);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn skipping_stops_one_job_and_leaves_the_rest_ready() {
        let dir = std::env::temp_dir().join(format!("av1c_skip_one_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (worker_tx, _worker_rx) = mpsc::channel();
        let flag = Arc::new(AtomicBool::new(false));
        let ids: Vec<u64> = {
            let mut state = lock(&shared);
            let ids = ["a.mkv", "b.mkv", "c.mkv"]
                .map(|name| {
                    let mut job = EncodingJob::new(dir.join(name));
                    job.status = JobStatus::Ready;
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
                    // An identity taken from the directory does not match the
                    // file; the worker thread reports an error at once.
                    job.source_identity = Some(crate::queue::SourceIdentity::from_metadata(
                        &std::fs::metadata(&dir).unwrap(),
                    ));
                    state.queue.push(job)
                })
                .to_vec();
            state.queue.state.jobs[0].status = JobStatus::Encoding { progress: 5.0 };
            state.session = Some(EncodeSession {
                job_ids: vec![ids[0]],
                cancel_flag: flag.clone(),
            });
            state.encoding_active = true;
            ids
        };

        let (code, _) = api::queue_skip(&shared, &serde_json::json!({"id": ids[0]}));
        assert_eq!(code, 200);
        assert!(flag.load(Ordering::SeqCst));
        apply_worker_message(&shared, WorkerMessage::Cancelled);
        {
            let state = lock(&shared);
            let jobs = &state.queue.state.jobs;
            assert!(
                matches!(&jobs[0].status, JobStatus::Skipped { reason } if reason == "Cancelled")
            );
            assert!(jobs[0].can_retry());
            assert!(matches!(jobs[1].status, JobStatus::Ready));
            assert!(matches!(jobs[2].status, JobStatus::Ready));
            assert_eq!(state.queue.state.cancelled_count, 1);
            assert!(!state.encoding_active);
        }

        maybe_start_session(&shared, &worker_tx);

        let state = lock(&shared);
        let jobs = &state.queue.state.jobs;
        assert!(matches!(jobs[1].status, JobStatus::Encoding { .. }));
        assert!(matches!(jobs[2].status, JobStatus::Ready));
        drop(state);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_ready_rip_without_an_output_path_fails_instead_of_waiting() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (worker_tx, _worker_rx) = mpsc::channel();
        let id = {
            let mut state = lock(&shared);
            let mut rip =
                EncodingJob::new(std::path::PathBuf::from("/staging/rip-1-a/DISC_t00.mkv"));
            rip.status = JobStatus::Ready;
            rip.temporary = true;
            rip.metadata = Some(crate::analyzer::VideoMetadata {
                width: 1920,
                height: 1080,
                hdr_type: crate::analyzer::HdrType::Sdr,
                dv_profile: None,
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "hevc".to_string(),
                frame_rate_num: 24,
                frame_rate_den: 1,
                duration_secs: 1.0,
            });
            rip.source_identity = Some(crate::queue::SourceIdentity::from_metadata(
                &std::fs::metadata(std::env::temp_dir()).unwrap(),
            ));
            state.queue.push(rip)
        };

        maybe_start_session(&shared, &worker_tx);

        let state = lock(&shared);
        assert!(!state.encoding_active);
        assert!(matches!(
            state.queue.job_by_id(id).unwrap().status,
            JobStatus::Error { .. }
        ));
        assert_eq!(state.queue.state.error_count, 1);
    }

    #[test]
    fn a_probe_holds_the_flag_cancel_sets_and_skips_settled_jobs() {
        let mut state = DaemonState::new(AppConfig::default());
        let mut waiting = EncodingJob::new(std::path::PathBuf::from("a.mkv"));
        waiting.status = JobStatus::Analyzing;
        let waiting = state.queue.push(waiting);
        let mut cancelled = EncodingJob::new(std::path::PathBuf::from("b.mkv"));
        cancelled.status = JobStatus::Skipped {
            reason: "Cancelled".to_string(),
        };
        let cancelled = state.queue.push(cancelled);
        state.analysis_cancel.store(true, Ordering::Release);

        let cancel = claim_probe(&mut state, waiting).expect("an analyzing job is probed");
        assert!(!cancel.load(Ordering::Relaxed));
        state.analysis_cancel.store(true, Ordering::Release);
        assert!(
            cancel.load(Ordering::Relaxed),
            "cancel reaches the running probe"
        );
        assert!(claim_probe(&mut state, cancelled).is_none());
        assert!(claim_probe(&mut state, 999).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_ripped_title_with_a_non_utf8_path_is_marked_error() {
        use crate::disc::worker::DiscEvent;
        use std::os::unix::ffi::OsStringExt;

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (probe_tx, probe_rx) = mpsc::channel();
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("Title 0"));
            job.status = JobStatus::Ripping { progress: 0.0 };
            job.temporary = true;
            let id = state.queue.push(job);
            state.disc.job_ids = vec![id];
            state.disc.active = true;
            id
        };

        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::TitleReady {
                index: 0,
                path: std::path::PathBuf::from(std::ffi::OsString::from_vec(vec![0xff])),
            },
        );

        let state = lock(&shared);
        assert!(matches!(
            state.queue.job_by_id(id).unwrap().status,
            JobStatus::Error { .. }
        ));
        assert_eq!(state.queue.state.error_count, 1);
        assert!(probe_rx.try_recv().is_err());
    }

    #[test]
    fn a_run_stopped_by_an_error_does_not_count_its_titles_as_cancelled() {
        use crate::disc::DiscError;
        use crate::disc::worker::DiscEvent;

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (probe_tx, _probe_rx) = mpsc::channel();
        let ids: Vec<u64> = {
            let mut state = lock(&shared);
            let ids = ["Title 0", "Title 1", "Title 2"]
                .iter()
                .map(|name| {
                    let mut job = EncodingJob::new(std::path::PathBuf::from(*name));
                    job.status = JobStatus::Ripping { progress: 0.0 };
                    job.temporary = true;
                    state.queue.push(job)
                })
                .collect();
            state.disc.job_ids = ids;
            state.disc.active = true;
            state.disc.job_ids.clone()
        };

        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::Error {
                index: 0,
                error: DiscError::DiscChanged,
            },
        );

        let state = lock(&shared);
        let message = DiscError::DiscChanged.message(state.config.language);
        assert!(matches!(
            state.queue.job_by_id(ids[0]).unwrap().status,
            JobStatus::Error { .. }
        ));
        for id in &ids[1..] {
            assert!(matches!(
                &state.queue.job_by_id(*id).unwrap().status,
                JobStatus::Skipped { reason } if *reason == message
            ));
        }
        assert_eq!(state.queue.state.cancelled_count, 0);
        assert_eq!(state.queue.state.skipped_count, 2);
    }

    /// An extracted title is repointed at its file and handed to the prober
    /// right away, while the drive carries on with the next one.
    #[test]
    fn a_ripped_title_goes_straight_to_the_prober() {
        use crate::disc::worker::DiscEvent;

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (probe_tx, probe_rx) = mpsc::channel();
        let ids: Vec<u64> = {
            let mut state = lock(&shared);
            let ids = ["Title 0", "Title 1"]
                .iter()
                .map(|name| {
                    let mut job = EncodingJob::new(std::path::PathBuf::from(*name));
                    job.status = JobStatus::Ripping { progress: 0.0 };
                    job.temporary = true;
                    state.queue.push(job)
                })
                .collect();
            state.disc.job_ids = ids;
            state.disc.active = true;
            state.disc.job_ids.clone()
        };

        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::Ripping {
                index: 0,
                progress: 42.0,
            },
        );
        assert!(matches!(
            lock(&shared).queue.job_by_id(ids[0]).unwrap().status,
            JobStatus::Ripping { progress } if (progress - 42.0).abs() < f64::EPSILON
        ));

        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::TitleReady {
                index: 0,
                path: std::path::PathBuf::from("/staging/rip-a/DISC_t00.mkv"),
            },
        );
        assert_eq!(
            probe_rx.try_recv().unwrap(),
            (ids[0], "/staging/rip-a/DISC_t00.mkv".to_string())
        );
        assert!(matches!(
            lock(&shared).queue.job_by_id(ids[0]).unwrap().status,
            JobStatus::Analyzing
        ));
        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::Ripping {
                index: 0,
                progress: 99.0,
            },
        );
        assert!(
            matches!(
                lock(&shared).queue.job_by_id(ids[0]).unwrap().status,
                JobStatus::Analyzing
            ),
            "late rip progress must not overwrite a title that already extracted"
        );
        // The run is not over: the second title is still to come.
        assert!(lock(&shared).disc.active);

        apply_disc_event(
            &shared,
            &probe_tx,
            DiscEvent::Error {
                index: 1,
                error: crate::disc::DiscError::UnreadableDisc,
            },
        );
        let state = lock(&shared);
        assert!(matches!(
            state.queue.job_by_id(ids[1]).unwrap().status,
            JobStatus::Error { .. }
        ));
        assert!(!state.disc.active, "a failure ends the run");
        assert!(state.disc.error.is_some());
        assert_eq!(state.queue.state.error_count, 1);
        // A title that never became a file is not left waiting to be encoded
        // from one: only the extracted title is still in flight, at the prober.
        assert!(
            state.queue.state.jobs.iter().all(|job| !matches!(
                job.status,
                JobStatus::Ripping { .. } | JobStatus::Ready | JobStatus::Pending
            )),
            "a failed extraction left a job queued against a file that was never written"
        );
    }

    #[test]
    fn add_paths_reserves_each_source_once() {
        let dir = std::env::temp_dir().join(format!("av1c_daemon_add_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("movie.mkv");
        std::fs::write(&path, b"not a real video").unwrap();

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let (tx, _rx) = mpsc::channel();
        assert_eq!(
            add_paths(
                &shared,
                &tx,
                vec![path.clone(), dir.join(".").join("movie.mkv")],
                ""
            ),
            (1, 1, 0)
        );
        assert_eq!(add_paths(&shared, &tx, vec![path], ""), (0, 1, 0));
        assert_eq!(lock(&shared).queue.state.jobs.len(), 1);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn adding_after_finished_queue_starts_fresh_totals() {
        let dir = std::env::temp_dir().join(format!("av1c_daemon_fresh_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("new.mkv");
        std::fs::write(&path, b"not a real video").unwrap();

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        {
            let mut state = lock(&shared);
            let mut old = EncodingJob::new(std::path::PathBuf::from("/tmp/old.mkv"));
            old.status = JobStatus::Error {
                message: "old failure".to_string(),
            };
            state.queue.push(old);
            state.queue.state.converted_count = 7;
            state.queue.state.skipped_count = 9;
            state.queue.state.error_count = 3;
        }
        let (tx, _rx) = mpsc::channel();

        assert_eq!(add_paths(&shared, &tx, vec![path], ""), (1, 0, 0));
        let state = lock(&shared);
        assert_eq!(state.queue.state.converted_count, 0);
        assert_eq!(state.queue.state.skipped_count, 0);
        assert_eq!(state.queue.state.error_count, 0);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restored_jobs_outside_the_new_root_are_never_resumed() {
        let base = std::env::temp_dir().join(format!("av1c_restore_root_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let outside = base.join("outside");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let source = outside.join("movie.mkv");
        let output = outside.join("movie_av1.mkv");
        let partial = outside.join("movie_av1.part.123_4.mkv");
        std::fs::write(&source, b"source").unwrap();
        std::fs::write(&partial, b"partial").unwrap();

        let staged = outside.join("DISC_t00.mkv");
        std::fs::write(&staged, b"staged").unwrap();

        let mut queue = crate::queue::QueueState::new();
        let mut job = EncodingJob::new(source);
        job.output_path = Some(output);
        job.status = JobStatus::Encoding { progress: 50.0 };
        queue.jobs.push(job);
        let mut rip = EncodingJob::new(staged.clone());
        rip.status = JobStatus::Ready;
        rip.temporary = true;
        rip.metadata = Some(crate::analyzer::VideoMetadata {
            width: 1920,
            height: 1080,
            hdr_type: crate::analyzer::HdrType::Sdr,
            dv_profile: None,
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: "hevc".to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 1.0,
        });
        rip.source_identity = Some(crate::queue::SourceIdentity::from_metadata(
            &std::fs::metadata(&staged).unwrap(),
        ));
        queue.jobs.push(rip);
        let queue_file = base.join("queue.json");
        crate::queue::state::save(
            &queue_file,
            &crate::queue::QueueRef {
                state: &queue,
                ids: &[1, 2],
                next_id: 3,
            },
        )
        .unwrap();
        let config = AppConfig {
            daemon: crate::config::DaemonConfig {
                browse_root: root.to_string_lossy().into_owned(),
                ..crate::config::DaemonConfig::default()
            },
            disc: crate::config::DiscConfig {
                staging_directory: Some(base.join("staging").to_string_lossy().into_owned()),
                ..crate::config::DiscConfig::default()
            },
            ..AppConfig::default()
        };

        let (state, reprobe) = restore_state(config, &queue_file).unwrap();
        assert!(matches!(
            state.queue.state.jobs[0].status,
            JobStatus::Error { .. }
        ));
        assert_eq!(reprobe, Vec::<(u64, String)>::new());
        assert!(
            partial.exists(),
            "resume must not delete files outside browse_root"
        );
        assert!(matches!(state.queue.state.jobs[1].status, JobStatus::Ready));
        assert_eq!(state.queue.state.jobs[1].path, staged);
        assert!(staged.exists());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn an_unreadable_queue_file_is_reported_in_the_snapshot() {
        let base = std::env::temp_dir().join(format!("av1c_restore_bad_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let queue_file = base.join("queue.json");
        std::fs::write(&queue_file, b"{not json").unwrap();
        let config = AppConfig {
            disc: crate::config::DiscConfig {
                staging_directory: Some(base.join("staging").to_string_lossy().into_owned()),
                ..crate::config::DiscConfig::default()
            },
            ..AppConfig::default()
        };

        let (state, _) = restore_state(config, &queue_file).unwrap();
        let kept = state.unreadable_queue.clone().expect("the file is kept");
        assert_eq!(std::fs::read(&kept).unwrap(), b"{not json");
        let shared: SharedState = Arc::new(Mutex::new(state));
        let body = api::snapshot_wait(
            &shared,
            None,
            std::time::Duration::ZERO,
            std::time::Duration::ZERO,
        );
        let snapshot = crate::daemon::client::parse_snapshot(body).expect("a snapshot");
        assert_eq!(
            snapshot.unreadable_queue.as_deref(),
            Some(kept.display().to_string().as_str())
        );
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn restored_jobs_whose_files_are_gone_keep_their_paths() {
        let base = std::env::temp_dir().join(format!("av1c_restore_gone_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let output = root.join("movie_av1.mkv");
        std::fs::write(&output, b"encoded").unwrap();

        let mut queue = crate::queue::QueueState::new();
        let mut done = EncodingJob::new(root.join("movie.mkv"));
        done.output_path = Some(output);
        done.status = JobStatus::Done;
        queue.jobs.push(done);
        let mut pending = EncodingJob::new(root.join("gone").join("other.mkv"));
        pending.status = JobStatus::Pending;
        queue.jobs.push(pending);
        let queue_file = base.join("queue.json");
        crate::queue::state::save(
            &queue_file,
            &crate::queue::QueueRef {
                state: &queue,
                ids: &[1, 2],
                next_id: 3,
            },
        )
        .unwrap();
        let config_with_root = |browse_root: &std::path::Path| AppConfig {
            daemon: crate::config::DaemonConfig {
                browse_root: browse_root.to_string_lossy().into_owned(),
                ..crate::config::DaemonConfig::default()
            },
            disc: crate::config::DiscConfig {
                staging_directory: Some(base.join("staging").to_string_lossy().into_owned()),
                ..crate::config::DiscConfig::default()
            },
            ..AppConfig::default()
        };

        let (state, reprobe) = restore_state(config_with_root(&root), &queue_file).unwrap();
        let jobs = &state.queue.state.jobs;
        assert!(matches!(jobs[0].status, JobStatus::Done));
        assert_eq!(jobs[0].path, root.canonicalize().unwrap().join("movie.mkv"));
        assert!(jobs[0].output_path.is_some());
        assert!(matches!(jobs[1].status, JobStatus::Analyzing));
        assert!(reprobe.iter().any(|(id, _)| *id == 2));

        let saved = std::fs::read(&queue_file).unwrap();
        assert!(matches!(
            restore_state(config_with_root(&base.join("unmounted")), &queue_file),
            Err(AppError::Config(_))
        ));
        assert_eq!(std::fs::read(&queue_file).unwrap(), saved);
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn a_stopped_daemon_saves_the_session_for_the_next_start() {
        let dir =
            std::env::temp_dir().join(format!("av1c_shutdown_persist_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let queue_file = dir.join("queue.json");

        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        {
            let mut state = lock(&shared);
            let id = state
                .queue
                .push(EncodingJob::new(std::path::PathBuf::from("/tmp/movie.mkv")));
            state.queue.job_by_id_mut(id).unwrap().status = JobStatus::Pending;
            state.session = Some(EncodeSession {
                job_ids: vec![id],
                cancel_flag: Arc::new(AtomicBool::new(true)),
            });
            state.encoding_active = true;
            state.shutting_down.store(true, Ordering::SeqCst);
        }

        apply_worker_message(&shared, WorkerMessage::Cancelled);
        let mut last_saved = Vec::new();
        let mut last_warning = None;
        persist_queue(&shared, &queue_file, &mut last_saved, &mut last_warning);

        let (mut saved, _) = crate::queue::state::load(&queue_file);
        assert!(matches!(saved.state.jobs[0].status, JobStatus::Pending));
        crate::queue::state::resume(&mut saved);
        assert!(!saved.state.jobs[0].status.is_terminal());
        let _ = std::fs::remove_dir_all(dir);
    }

    fn video(codec_name: &str) -> crate::analyzer::VideoMetadata {
        crate::analyzer::VideoMetadata {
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
            duration_secs: 1.0,
        }
    }

    fn any_identity() -> crate::queue::SourceIdentity {
        crate::queue::SourceIdentity::from_path(std::env::current_exe().unwrap()).unwrap()
    }

    #[test]
    fn codec_consent_is_cleared_during_analysis() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let ids = [JobStatus::Pending, JobStatus::Analyzing].map(|status| {
            let mut job = EncodingJob::new("/tmp/av1c-gone/Movie.mkv".into());
            job.status = status;
            lock(&shared).queue.push(job)
        });
        {
            let mut state = lock(&shared);
            state.use_codec(VideoCodec::Vvc);
            let output = state.config.output.clone();
            for job in &mut state.queue.state.jobs {
                job.retarget(VideoCodec::Vvc, &output, crate::config::Encoder::SvtAv1);
                assert_eq!(job.target, None);
            }
            let jobs = &state.queue.state.jobs;
            assert!(matches!(jobs[0].status, JobStatus::Pending));
            assert!(matches!(jobs[1].status, JobStatus::Analyzing));
        }

        let analysis = AnalysisResult {
            metadata: video("av1"),
            audio_tracks: Vec::new(),
            subtitle_tracks: Vec::new(),
            source_identity: any_identity(),
        };
        apply_analysis_result(&shared, ids[1], Ok(analysis));

        let state = lock(&shared);
        let job = state.queue.job_by_id(ids[1]).unwrap();
        assert!(matches!(job.status, JobStatus::AwaitingConfig));
        assert_eq!((job.target, job.remux_only), (None, false));
        assert_eq!(
            job.output_path.as_deref(),
            Some(std::path::Path::new("/tmp/av1c-gone/Movie_vvc.mkv"))
        );
    }

    #[test]
    fn codec_consent_is_checked_before_a_session_starts() {
        for target in [None, Some(VideoCodec::Av1), Some(VideoCodec::Av2)] {
            let mut state = DaemonState::new(AppConfig::default());
            state.use_codec(VideoCodec::Vvc);
            let mut job = EncodingJob::new("/tmp/av1c-gone/Movie.mkv".into());
            job.metadata = Some(video("h264"));
            job.source_identity = Some(any_identity());
            job.output_path = Some("/tmp/av1c-gone/Movie_vvc.mkv".into());
            job.status = JobStatus::Ready;
            job.target = target;
            state.queue.push(job);
            let shared = Arc::new(Mutex::new(state));
            let (worker_tx, _worker_rx) = mpsc::channel();

            maybe_start_session(&shared, &worker_tx);

            let state = lock(&shared);
            assert!(!state.encoding_active, "{target:?}");
            assert!(state.encode_worker.is_none(), "{target:?}");
        }
    }

    #[test]
    fn codec_probe_runs_once_per_listed_output_with_the_queue_unlocked() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let before = api::snapshot(&shared).1;
        let sampled = std::cell::RefCell::new(Vec::new());

        publish_codec_support(
            &shared,
            |encoder| encoder == "libvvenc",
            |codec, container| {
                assert!(shared.try_lock().is_ok());
                sampled.borrow_mut().push((codec, container.to_string()));
                if container == "mp4" {
                    ProbeStatus::Available
                } else {
                    ProbeStatus::DecodeFailed
                }
            },
        );

        let expected = ["mkv", "mp4"].map(|container| (VideoCodec::Vvc, container.to_string()));
        assert_eq!(*sampled.borrow(), expected);
        let (body, tag, _) = api::snapshot(&shared);
        assert_ne!(tag, before);
        assert_eq!(
            body["codec_support"],
            serde_json::json!({
                "vvc_mkv": "decode_failed",
                "vvc_mp4": "available",
                "av2_mp4": "missing_encoder",
            })
        );
    }

    #[test]
    fn codec_probe_holds_or_fails_confirmed_jobs_without_starting_them() {
        for (codec, extension, status) in [
            (VideoCodec::Vvc, "mkv", ProbeStatus::Checking),
            (VideoCodec::Vvc, "mkv", ProbeStatus::EncodeFailed),
            (VideoCodec::Av2, "mp4", ProbeStatus::Checking),
            (VideoCodec::Av2, "mp4", ProbeStatus::DecodeFailed),
            (VideoCodec::Av2, "ivf", ProbeStatus::InvalidOutput),
        ] {
            let mut state = DaemonState::new(AppConfig::default());
            state.use_codec(codec);
            state.deps.codecs.set(codec, extension, status);
            let mut job = EncodingJob::new("/tmp/av1c-gone/Movie.mkv".into());
            job.metadata = Some(video("h264"));
            job.source_identity = Some(any_identity());
            job.output_path = Some(format!("/tmp/av1c-gone/Movie_out.{extension}").into());
            job.status = JobStatus::Ready;
            job.target = Some(codec);
            state.queue.push(job);
            let shared = Arc::new(Mutex::new(state));
            let (worker_tx, _worker_rx) = mpsc::channel();

            maybe_start_session(&shared, &worker_tx);

            let state = lock(&shared);
            assert!(state.encode_worker.is_none(), "{status:?}");
            let job = &state.queue.state.jobs[0];
            if status == ProbeStatus::Checking {
                assert!(matches!(job.status, JobStatus::Ready));
            } else {
                assert!(matches!(&job.status, JobStatus::Error { message }
                    if *message == state.output_refusal(codec, extension).unwrap()));
            }
        }
    }

    /// The settings are AV1; the queue was saved under other choices.
    #[test]
    fn codec_consent_survives_a_restart_only_for_the_codec_in_the_settings() {
        let dir = std::env::temp_dir().join(format!("av1c_consent_boot_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut queue = crate::queue::QueueState::new();
        for target in [Some(VideoCodec::Av1), Some(VideoCodec::Vvc), None] {
            let mut job = EncodingJob::new(dir.join("Movie.mkv"));
            job.metadata = Some(video("h264"));
            job.source_identity = Some(any_identity());
            job.output_path = Some(dir.join("Movie_vvc.mkv"));
            job.status = JobStatus::Ready;
            job.target = target;
            queue.jobs.push(job);
        }
        let file = dir.join("queue.json");
        crate::queue::state::save(
            &file,
            &crate::queue::state::QueueRef {
                state: &queue,
                ids: &[1, 2, 3],
                next_id: 4,
            },
        )
        .unwrap();

        let (state, _) = restore_state(AppConfig::default(), &file).unwrap();

        let jobs = &state.queue.state.jobs;
        assert!(matches!(jobs[0].status, JobStatus::Ready));
        assert_eq!(jobs[0].target, Some(VideoCodec::Av1));
        for job in &jobs[1..] {
            assert!(matches!(job.status, JobStatus::AwaitingConfig));
            assert_eq!(job.target, None);
            assert_eq!(job.output_path, Some(dir.join("Movie_av1.mkv")));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_late_analysis_error_does_not_overwrite_a_failed_job() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("gone.mkv"));
            job.status = JobStatus::Error {
                message: "probe failed".to_string(),
            };
            state.queue.push(job)
        };
        apply_analysis_result(&shared, id, Err(AppError::Analysis("late".to_string())));
        let state = lock(&shared);
        assert!(matches!(
            &state.queue.job_by_id(id).unwrap().status,
            JobStatus::Error { message } if message == "probe failed"
        ));
        assert_eq!(state.queue.state.error_count, 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_settled_disc_run_sweeps_orphaned_staging_directories() {
        let root = std::env::temp_dir().join(format!("av1c_settle_sweep_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let orphan = crate::disc::staging::staged_rip(&root, u32::MAX);

        let mut config = AppConfig::default();
        config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
        let shared = Arc::new(Mutex::new(DaemonState::new(config)));
        let mut was_active = false;

        sweep_after_disc_run(&shared, &mut was_active, Duration::ZERO);
        assert!(orphan.exists(), "no run has settled yet");
        lock(&shared).disc.active = true;
        sweep_after_disc_run(&shared, &mut was_active, Duration::ZERO);
        assert!(orphan.exists(), "the run is still going");
        lock(&shared).disc.settle();
        sweep_after_disc_run(&shared, &mut was_active, Duration::ZERO);
        assert!(!orphan.exists());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn joining_http_threads_gives_up_after_the_grace() {
        let quick = thread::spawn(|| {});
        let stuck = thread::spawn(|| thread::sleep(Duration::from_secs(2)));
        assert!(!join_within(vec![quick, stuck], Duration::from_millis(200)));
        assert!(join_within(
            vec![thread::spawn(|| {})],
            Duration::from_secs(1)
        ));
    }

    #[test]
    fn draining_a_daemon_stop_leaves_an_encoding_job_for_resume() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("movie.mkv"));
            job.status = JobStatus::Encoding { progress: 40.0 };
            let id = state.queue.push(job);
            state.session = Some(EncodeSession {
                job_ids: vec![id],
                cancel_flag: Arc::new(AtomicBool::new(true)),
            });
            state.encoding_active = true;
            state.shutting_down.store(true, Ordering::SeqCst);
            id
        };
        let (worker_tx, worker_rx) = mpsc::channel();
        drop(worker_tx);
        let (disc_tx, disc_rx) = mpsc::channel();
        drop(disc_tx);
        let (probe_tx, _probe_rx) = mpsc::channel();

        drain_shutdown_channels(&shared, &worker_rx, &disc_rx, &probe_tx);

        assert!(matches!(
            lock(&shared).queue.job_by_id(id).unwrap().status,
            JobStatus::Encoding { .. }
        ));
    }

    #[test]
    fn a_stop_during_analysis_leaves_the_job_for_resume() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("movie.mkv"));
            job.status = JobStatus::Analyzing;
            state.shutting_down.store(true, Ordering::SeqCst);
            state.queue.push(job)
        };
        apply_analysis_result(&shared, id, Err(AppError::Cancelled));
        assert!(matches!(
            lock(&shared).queue.job_by_id(id).unwrap().status,
            JobStatus::Analyzing
        ));
    }

    #[test]
    fn draining_shutdown_skips_a_job_still_marked_encoding() {
        let shared = Arc::new(Mutex::new(DaemonState::new(AppConfig::default())));
        let id = {
            let mut state = lock(&shared);
            let mut job = EncodingJob::new(std::path::PathBuf::from("movie.mkv"));
            job.status = JobStatus::Encoding { progress: 40.0 };
            let id = state.queue.push(job);
            state.session = Some(EncodeSession {
                job_ids: vec![id],
                cancel_flag: Arc::new(AtomicBool::new(true)),
            });
            state.encoding_active = true;
            id
        };
        let (worker_tx, worker_rx) = mpsc::channel();
        drop(worker_tx);
        let (disc_tx, disc_rx) = mpsc::channel();
        drop(disc_tx);
        let (probe_tx, _probe_rx) = mpsc::channel();

        drain_shutdown_channels(&shared, &worker_rx, &disc_rx, &probe_tx);

        let state = lock(&shared);
        assert!(matches!(
            &state.queue.job_by_id(id).unwrap().status,
            JobStatus::Skipped { reason } if reason == "Cancelled"
        ));
        assert!(!state.encoding_active);
    }
}
