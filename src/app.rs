pub mod settings;

use crate::analyzer::{DvMode, HdrType};
use crate::config::appearance::Appearance;
use crate::config::{AppConfig, Encoder};
use crate::daemon::client::{ClientError, ClientEvent, ClientRequest, RequestKind};
use crate::disc::{DiscDrive, DiscSource, DiscTitle};
use crate::i18n::{Msg, t};
use crate::queue::{EncodingJob, JobStatus, QueueState, is_video_file};
use crate::tracks::TrackSelection;
use crate::ui::theme::ColorDepth;
use crate::utils::DependencyStatus;
use ratatui::widgets::ListState;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;
use tracing::{info, warn};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Home,
    FileExplorer,
    FileConfirm,
    DiscDrives,
    DiscTitles,
    TrackConfig,
    Queue,
    Finish,
    Configuration,
    Dependencies,
}

/// Current disc discovery, scan, or rip UI state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscState {
    Discovering,
    Scanning,
    Cancelling,
    Ready,
    /// Already translated, ready to render.
    Failed(String),
}

/// Cached metadata for one file-explorer row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub is_dir: bool,
    /// `None` for directories and for files whose metadata could not be read.
    pub size: Option<u64>,
}

impl Entry {
    /// The ".." row, which carries no metadata of its own.
    fn parent() -> Self {
        Self {
            path: PathBuf::from(".."),
            is_dir: true,
            size: None,
        }
    }

    pub fn is_parent(&self) -> bool {
        self.path == Path::new("..")
    }

    pub fn name(&self) -> String {
        self.path.file_name().map_or_else(
            || self.path.to_string_lossy().to_string(),
            |n| n.to_string_lossy().to_string(),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SelectionMode {
    File,
    Folder,
    FolderRecursive,
    /// Picking a ripped disc folder or an ISO image instead of a video file.
    DiscFolder,
    /// Picking the folder for the path setting selected on the Settings screen.
    SettingFolder,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TrackFocus {
    Audio,
    Subtitle,
    Confirm,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConfirmAction {
    CancelEncoding,
    CancelDisc,
    ExitApp,
    DiscardConfigChanges,
    CancelAnalysis,
    NewConversion,
    /// Remove the ripped title at this queue index, deleting its staging files.
    RemoveRip(usize),
    /// Clear finished jobs, some of them ripped titles.
    ClearFinishedRips,
    /// Stop encoding the job with this daemon id.
    SkipFile(u64),
    /// Use the track choices of the open file, with this daemon id, for every
    /// other waiting file.
    ApplyToRemaining(u64),
}

impl ConfirmAction {
    /// Whether the dialog acts on jobs of the daemon run it was opened under.
    fn names_queue_jobs(self) -> bool {
        matches!(
            self,
            Self::RemoveRip(_)
                | Self::ClearFinishedRips
                | Self::CancelEncoding
                | Self::CancelAnalysis
                | Self::CancelDisc
                | Self::SkipFile(_)
                | Self::ApplyToRemaining(_)
        )
    }

    /// Whether the question is about one file and lapses with it.
    fn names_one_file(self) -> bool {
        matches!(self, Self::SkipFile(_) | Self::ApplyToRemaining(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Success,
    Warning,
    Error,
}

/// Connection to the daemon this TUI is attached to.
// Independent connection flags, read one at a time.
#[allow(clippy::struct_excessive_bools)]
pub struct RemoteSession {
    pub requests: mpsc::Sender<ClientRequest>,
    pub events: Receiver<ClientEvent>,
    /// Daemon job ids, `ids[i]` for `queue.jobs[i]`.
    pub ids: Vec<u64>,
    /// `taken_ms` of the last applied snapshot.
    pub last_taken_ms: u64,
    /// Daemon run id of the last snapshot.
    pub instance: u64,
    pub reachable: bool,
    /// The daemon answered 401 to this TUI's token.
    pub token_rejected: bool,
    /// Version of a daemon run that differs from this TUI's version.
    pub version_mismatch: Option<String>,
    /// The daemon's host-level settings are read-only for this TUI.
    pub host_settings_read_only: bool,
    /// Jobs shown on the file confirmation screen and not yet sent.
    pub pending: Vec<EncodingJob>,
    /// Folder and add mode the pending jobs were previewed from.
    pub pending_folder: Option<(String, &'static str)>,
    /// Folder previews cancelled before their reply arrived.
    pub cancelled_previews: usize,
    pub was_encoding: bool,
    /// The codec new choices are for, as of the last snapshot.
    pub live_codec: crate::config::VideoCodec,
    /// Which experimental outputs the daemon's `FFmpeg` produces.
    pub codec_support: crate::config::CodecSupport,
    /// The last snapshot had jobs pending or analyzing.
    pub was_analyzing: bool,
    /// The daemon runs a drive listing, disc scan or rip.
    pub disc_active: bool,
    /// The track selection awaiting its reply.
    tracks_in_flight: Option<SentTracks>,
}

impl RemoteSession {
    /// A reachable session with no snapshot applied yet.
    pub fn new(requests: mpsc::Sender<ClientRequest>, events: Receiver<ClientEvent>) -> Self {
        Self {
            requests,
            events,
            ids: Vec::new(),
            last_taken_ms: 0,
            instance: 0,
            reachable: true,
            token_rejected: false,
            version_mismatch: None,
            host_settings_read_only: false,
            pending: Vec::new(),
            pending_folder: None,
            cancelled_previews: 0,
            was_encoding: false,
            live_codec: crate::config::VideoCodec::default(),
            codec_support: crate::config::CodecSupport::default(),
            was_analyzing: false,
            disc_active: false,
            tracks_in_flight: None,
        }
    }

    /// Takes the daemon run of `snapshot` as current when it differs from the
    /// last one: resets the snapshot clock, encode tracking and the track
    /// selection in flight, and records a version mismatch. Returns whether
    /// the run changed.
    fn follow_instance(&mut self, snapshot: &crate::daemon::client::RemoteSnapshot) -> bool {
        if snapshot.instance == self.instance {
            return false;
        }
        self.instance = snapshot.instance;
        self.last_taken_ms = 0;
        self.tracks_in_flight = None;
        self.was_encoding = snapshot.encoding_active;
        self.version_mismatch =
            (snapshot.version != env!("CARGO_PKG_VERSION")).then(|| snapshot.version.clone());
        true
    }
}

/// The per-job choices made on Track Config.
#[derive(Clone, PartialEq)]
struct TrackChoices {
    selection: TrackSelection,
    remux_only: bool,
    dv_mode: Option<DvMode>,
}

impl TrackChoices {
    fn of(job: &EncodingJob) -> Self {
        Self {
            selection: job.track_selection.clone(),
            remux_only: job.remux_only,
            dv_mode: job.dv_mode,
        }
    }
}

/// Choices not confirmed yet, with those the job had before them.
struct TrackDraft {
    original: TrackChoices,
    edited: TrackChoices,
}

/// A track selection sent to the daemon.
struct SentTracks {
    id: u64,
    choices: TrackChoices,
    /// Set when it also applies to the other waiting jobs: those whose drafts
    /// it replaces, with their choices at that time.
    replaces: Option<Vec<(u64, TrackChoices)>>,
}

/// Main application state
// Flat screen-state flags, read one at a time.
#[allow(clippy::struct_excessive_bools)]
pub struct App {
    /// Resolved for this terminal only; daemon snapshots never replace it.
    pub palette: crate::ui::theme::Palette,
    pub appearance: Appearance,
    pub saved_appearance: Appearance,
    color_depth: ColorDepth,
    pending_settings: Option<settings::PendingSave>,
    pub current_screen: Screen,
    pub should_quit: bool,
    pub selection_mode: SelectionMode,

    // File explorer
    pub current_dir: PathBuf,
    pub dir_entries: Vec<Entry>,
    /// Name to highlight in the next listing: the folder just left, or the
    /// entry highlighted before a reload.
    explorer_return: Option<OsString>,
    /// The open folder is being left for one the daemon has yet to list.
    explorer_opening: bool,
    /// Folder requests without a reply. Only the last reply counts.
    explorer_requests: usize,
    /// Hidden files and folders are listed too.
    pub show_hidden: bool,
    /// Search text in the open folder and the row it started from.
    pub explorer_search: Option<(String, usize)>,
    pub explorer_index: usize,
    pub explorer_list_state: ListState,
    // Queue state
    pub queue: QueueState,
    pub queue_cursor: usize,
    /// First visible job in the queue's single-row viewport.
    pub queue_offset: usize,

    // Track config
    pub track_focus: TrackFocus,
    pub audio_cursor: usize,
    pub subtitle_cursor: usize,
    pub audio_list_state: ListState,
    pub subtitle_list_state: ListState,

    // Home menu
    pub home_index: usize,

    // Multi-file selection
    pub selected_files: Vec<PathBuf>,
    /// Index of the first job added by the current explorer selection.
    pub batch_start: usize,
    pub file_confirm_scroll: usize,
    pub file_confirm_list_state: ListState,

    // Disc ripping
    pub disc_drives: Vec<DiscDrive>,
    pub disc_drive_cursor: usize,
    pub disc_drive_list_state: ListState,
    pub disc_titles: Vec<DiscTitle>,
    pub disc_cursor: usize,
    pub disc_list_state: ListState,
    /// Title ids marked with Space, in the order they were marked.
    pub disc_selected: Vec<u32>,
    pub disc_state: DiscState,
    /// What the current scan or rip is reading from.
    pub disc_source: Option<DiscSource>,

    // Encoding
    pub encoding_active: bool,

    // Configuration
    pub config: AppConfig,
    /// ffmpeg and ffprobe are on PATH — without these nothing works
    pub deps: bool,
    /// This `FFmpeg` build has libvmaf, which only VMAF verification needs
    pub vmaf_deps: bool,
    /// Whether this `FFmpeg` build can encode Opus
    pub opus_deps: bool,
    /// Whether the configured encoder exists in this `FFmpeg` build
    pub encoder_deps: bool,

    // UI state
    pub message: Option<String>,
    pub message_kind: MessageKind,
    pub message_expiry: Option<Instant>,
    pub confirm_dialog: Option<(ConfirmAction, bool)>,
    /// Dolby Vision mode dialog: selected option (0 = keep DV, 1 = HDR10)
    pub dv_dialog: Option<usize>,
    /// Vertical offset for the active screen's detail panel.
    pub detail_scroll: u16,

    /// Unconfirmed choices of jobs that are not open, by daemon job id.
    track_drafts: HashMap<u64, TrackDraft>,
    /// The job open on Track Config and its choices before this TUI edited them.
    track_baseline: Option<(u64, TrackChoices)>,

    // Config screen state
    pub config_selected: usize,
    pub config_list_state: ListState,
    pub config_edit_buffer: Option<String>,
    pub config_edit_cursor: usize,
    /// Custom quality values set aside while another preset is selected.
    pub custom_presets: Option<crate::config::EncodingPresetsConfig>,
    /// `custom_presets` as of the last save, which discarding returns to.
    saved_custom_presets: Option<crate::config::EncodingPresetsConfig>,
    /// The configuration as last loaded or saved. Encodes, analysis and track
    /// choices read it; the Settings screen edits `config`.
    pub saved_config: AppConfig,

    // Dependencies screen state
    /// Prerequisite report captured when the screen was opened.
    pub deps_report: Vec<crate::utils::DependencyReport>,
    pub deps_selected: usize,
    pub deps_list_state: ListState,

    /// The `?` overlay is shown over the current screen.
    pub help_open: bool,

    // Finish screen
    pub finish_cursor: usize,
    pub finish_list_state: ListState,

    pub session: RemoteSession,
}

/// `cursor` moved one row down (`forward`) or up in a list of `len` rows,
/// stopping at either end.
fn step_cursor(cursor: usize, len: usize, forward: bool) -> usize {
    if forward {
        (cursor + 1).min(len.saturating_sub(1))
    } else {
        cursor.saturating_sub(1)
    }
}

impl App {
    /// An app attached to the daemon, showing its first snapshot; sends `SettingsAccess`.
    pub fn attached(
        config: AppConfig,
        session: RemoteSession,
        first: &crate::daemon::client::RemoteSnapshot,
    ) -> Self {
        let (queue, ids) = first.queue_state();
        let _ = session.requests.send(ClientRequest::SettingsAccess);
        let session = RemoteSession {
            ids,
            last_taken_ms: first.taken_ms,
            instance: first.instance,
            reachable: true,
            was_encoding: first.encoding_active,
            live_codec: first.live_codec,
            codec_support: first.codec_support,
            disc_active: first.disc.active,
            ..session
        };
        let mut app = Self::with_config(config, session);
        app.queue = queue;
        app.encoding_active = first.encoding_active;
        app.mirror_disc(&first.disc);
        if first.encoding_active {
            app.current_screen = Screen::Queue;
        }
        app.session.was_analyzing = app.analysis_active();
        if let Some(kept) = &first.unreadable_queue {
            let msg = t(app.config.language, Msg::QueueUnreadable).replace("{path}", kept);
            app.set_message(&msg);
        }
        app.load_appearance();
        app
    }

    pub fn send_to_daemon(&self, request: ClientRequest) {
        let _ = self.session.requests.send(request);
    }

    fn daemon_id(&self, index: usize) -> Option<u64> {
        self.session.ids.get(index).copied()
    }

    pub fn host_settings_read_only(&self) -> bool {
        self.session.host_settings_read_only
    }

    /// Asks only when closing would lose something. The daemon keeps working.
    pub fn request_exit(&mut self) {
        if self.unsaved_settings() || self.unconfirmed_choices() {
            self.confirm_dialog = Some((ConfirmAction::ExitApp, false));
        } else {
            self.should_quit = true;
        }
    }

    /// Waits until the daemon has answered every request sent so far; none can
    /// be sent afterwards. Calls `waiting` once if that is not almost
    /// immediate. Errs with the last change that failed.
    pub fn finish_requests(&mut self, waiting: impl FnOnce()) -> Result<(), String> {
        // Dropping the sender ends the action thread once its queue is empty.
        self.session.requests = mpsc::channel().0;
        let started = Instant::now();
        let mut waiting = Some(waiting);
        let mut outcome = Ok(());
        loop {
            match self
                .session
                .events
                .recv_timeout(std::time::Duration::from_millis(50))
            {
                Ok(ClientEvent::Finished) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return outcome;
                }
                Ok(ClientEvent::Snapshot(snapshot)) => self.apply_snapshot(&snapshot),
                Ok(ClientEvent::Unreachable(_)) => self.session.reachable = false,
                Ok(ClientEvent::Reachable) => self.session.reachable = true,
                Ok(ClientEvent::Reply {
                    request,
                    result: Err(error),
                }) if !request.only_reads() => {
                    outcome = Err(t(self.config.language, Msg::DaemonRequestFailed)
                        .replace("{error}", &error.to_string()));
                }
                _ => {}
            }
            if started.elapsed() > std::time::Duration::from_millis(300)
                && let Some(waiting) = waiting.take()
            {
                waiting();
            }
        }
    }

    /// Whether files in review or track choices still need confirming.
    pub fn unconfirmed_choices(&self) -> bool {
        !self.session.pending.is_empty() || self.has_track_drafts()
    }

    /// Whether characters are text rather than shortcuts.
    pub fn is_typing(&self) -> bool {
        self.config_edit_buffer.is_some()
            || (self.current_screen == Screen::FileExplorer && self.explorer_search.is_some())
    }

    /// Whether a setting is changed or still being typed.
    pub fn unsaved_settings(&self) -> bool {
        self.config_is_dirty() || self.config_edit_buffer.is_some()
    }

    /// Whether the attached daemon is unreachable, rejects this TUI's token,
    /// or runs a different version.
    pub fn daemon_blocked(&self) -> bool {
        self.blocked_status().is_some()
    }

    /// The status line shown while the attached daemon is blocked.
    fn blocked_status(&self) -> Option<String> {
        let remote = &self.session;
        let lang = self.config.language;
        if let Some(version) = &remote.version_mismatch {
            Some(
                t(lang, Msg::DaemonVersionMismatch)
                    .replace("{daemon}", version)
                    .replace("{tui}", env!("CARGO_PKG_VERSION")),
            )
        } else if remote.token_rejected {
            Some(t(lang, Msg::DaemonTokenRejected).to_string())
        } else if !remote.reachable {
            Some(t(lang, Msg::DaemonUnreachableRetrying).to_string())
        } else {
            None
        }
    }

    /// Applies every pending event from the attached daemon without blocking.
    pub fn process_client_events(&mut self) {
        let remote = &self.session;
        let events: Vec<ClientEvent> = remote.events.try_iter().collect();
        let before = self.blocked_status();
        let mut mixed_save_failed = false;
        for event in events {
            match event {
                ClientEvent::Snapshot(snapshot) => self.apply_snapshot(&snapshot),
                ClientEvent::Unreachable(reason) => {
                    warn!("Daemon unreachable: {reason}");
                    self.session.reachable = false;
                    self.session.token_rejected = false;
                }
                ClientEvent::TokenRejected => {
                    warn!("Daemon rejected the access token");
                    self.session.reachable = true;
                    self.session.token_rejected = true;
                }
                ClientEvent::Finished => {}
                ClientEvent::Reachable => {
                    self.session.reachable = true;
                    self.session.token_rejected = false;
                    self.send_to_daemon(ClientRequest::SettingsAccess);
                }
                ClientEvent::Reply { request, result } => {
                    mixed_save_failed |= request == RequestKind::SettingsSet
                        && result.is_err()
                        && self
                            .pending_settings
                            .as_ref()
                            .is_some_and(|save| save.appearance_saved);
                    self.apply_reply(request, result);
                }
            }
        }
        let after = self.blocked_status();
        if after != before {
            if before.is_some() && self.message == before {
                self.clear_message();
            }
            if let Some(status) = &after {
                // A failed save and loss of connection can arrive in the same poll.
                if mixed_save_failed {
                    let message = t(self.config.language, Msg::AppearanceOnlySaved)
                        .replace("{error}", status);
                    self.set_timed_error(&message, 6);
                } else {
                    self.set_message(status);
                }
            }
        } else if let Some(status) = &after
            && self.message.is_none()
        {
            self.set_message(status);
        }
    }

    /// Applies the daemon's answer to a request this app sent.
    fn apply_reply(&mut self, request: RequestKind, result: Result<Value, ClientError>) {
        if request == RequestKind::AddPreview && self.session.cancelled_previews > 0 {
            self.session.cancelled_previews -= 1;
            return;
        }
        if request == RequestKind::Browse {
            self.explorer_requests = self.explorer_requests.saturating_sub(1);
        }
        let value = match result {
            Ok(value) => value,
            Err(error) if request == RequestKind::SettingsSet => {
                self.finish_settings_save(Err(error));
                return;
            }
            Err(error) => {
                match &error {
                    ClientError::Http { status: 401, .. } => self.session.token_rejected = true,
                    ClientError::Http { error, .. } => self.set_timed_error(error, 5),
                    ClientError::Unreachable(_) | ClientError::BadResponse(_) => {
                        let message = t(self.config.language, Msg::DaemonRequestFailed)
                            .replace("{error}", &error.to_string());
                        self.set_timed_error(&message, 5);
                    }
                }
                self.request_failed(request);
                return;
            }
        };
        let lang = self.config.language;
        match request {
            RequestKind::Browse => self.show_daemon_directory(&value),
            RequestKind::AddPreview => self.accept_previewed_files(&value),
            RequestKind::ClearFinished => {
                let removed = value["removed"].as_u64().unwrap_or(0);
                let message = t(lang, Msg::RemovedFinished).replace("{n}", &removed.to_string());
                self.set_timed_success(&message, 3);
            }
            RequestKind::SetTracks => {
                self.tracks_applied(&value);
                self.dismiss_lapsed_question();
            }
            RequestKind::DiscsList => {
                let Ok(drives) = serde_json::from_value::<Vec<DiscDrive>>(value["drives"].clone())
                else {
                    return;
                };
                self.disc_drives = drives;
                self.disc_state = DiscState::Ready;
                if self.current_screen == Screen::DiscDrives && self.disc_drives.len() == 1 {
                    self.scan_disc(0);
                }
            }
            RequestKind::SettingsGet => self.load_daemon_settings(value),
            RequestKind::SettingsSet => self.finish_settings_save(Ok(value)),
            RequestKind::SettingsAccess => {
                let local = value["local"].as_bool().unwrap_or(false);
                self.session.host_settings_read_only = !local;
            }
            RequestKind::ServiceSet => {
                let installed = value["enabled"].as_bool().unwrap_or(false);
                let msg = if installed {
                    Msg::DaemonServiceInstalled
                } else {
                    Msg::DaemonServiceUninstalled
                };
                self.set_timed_success(t(lang, msg), 5);
            }
            RequestKind::Add | RequestKind::AddFolder => {
                if value["added"].as_u64() == Some(0) {
                    self.set_timed_message(t(lang, Msg::NothingAdded), 4);
                }
            }
            RequestKind::Retry => {
                let refused = value["refused"].as_u64().unwrap_or(0);
                if refused > 0 {
                    let message = t(lang, Msg::RetryRefused).replace("{n}", &refused.to_string());
                    self.set_timed_message(&message, 5);
                }
                let retried = value["retried"].as_u64().unwrap_or(0);
                if retried > 0 && self.current_screen == Screen::Finish {
                    self.navigate_to_queue();
                }
            }
            RequestKind::Remove
            | RequestKind::Skip
            | RequestKind::MoveUp
            | RequestKind::Cancel
            | RequestKind::CancelAnalysis
            | RequestKind::DiscsScan
            | RequestKind::DiscsRip
            | RequestKind::DiscsCancel => {}
        }
    }

    /// Settles the screen after the daemon refused `request`.
    fn request_failed(&mut self, request: RequestKind) {
        match request {
            RequestKind::Browse if self.explorer_requests > 0 => {}
            // A folder that cannot be opened leaves the current one in place.
            RequestKind::Browse if std::mem::take(&mut self.explorer_opening) => {
                self.explorer_return = None;
            }
            // A refused start folder falls back once to the daemon's own.
            RequestKind::Browse if !self.current_dir.as_os_str().is_empty() => {
                self.current_dir = PathBuf::new();
                self.refresh_dir_entries();
            }
            RequestKind::AddPreview => {
                self.session.pending_folder = None;
            }
            RequestKind::SetTracks => {
                self.session.tracks_in_flight = None;
                if self.current_screen == Screen::TrackConfig {
                    self.navigate_to_queue();
                }
            }
            _ => {}
        }
    }

    /// Fills the explorer from a daemon directory listing.
    fn show_daemon_directory(&mut self, listing: &Value) {
        if self.explorer_requests > 0 {
            return;
        }
        let Some(path) = listing["path"].as_str() else {
            return;
        };
        self.current_dir = PathBuf::from(path);
        self.dir_entries.clear();
        if listing["parent"].is_string() {
            self.dir_entries.push(Entry::parent());
        }
        let names = |key: &str| listing[key].as_array().cloned().unwrap_or_default();
        for dir in names("dirs") {
            if let Some(name) = dir["name"].as_str() {
                self.dir_entries.push(Entry {
                    path: self.current_dir.join(name),
                    is_dir: true,
                    size: None,
                });
            }
        }
        let disc_images = self.selection_mode == SelectionMode::DiscFolder;
        for file in names("files") {
            let listed = file["is_video"].as_bool() == Some(true)
                || (disc_images && file["is_iso"].as_bool() == Some(true));
            if let (true, Some(name)) = (listed, file["name"].as_str()) {
                self.dir_entries.push(Entry {
                    path: self.current_dir.join(name),
                    is_dir: false,
                    size: file["size"].as_u64(),
                });
            }
        }
        self.explorer_opening = false;
        let name = self.explorer_return.take();
        let row = self
            .dir_entries
            .iter()
            .position(|entry| name.is_some() && entry.path.file_name() == name.as_deref());
        let row = row.unwrap_or(0);
        self.explorer_move_to(row);
        // Text still being typed now searches the new listing.
        if let Some((_, start)) = &mut self.explorer_search {
            *start = row;
        }
        self.edit_explorer_search(|_| {});
    }

    /// Shows the files a folder preview found, when the explorer still waits for them.
    fn accept_previewed_files(&mut self, preview: &Value) {
        if self.session.pending_folder.is_none() || self.current_screen != Screen::FileExplorer {
            self.session.pending_folder = None;
            return;
        }
        let paths = preview["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(PathBuf::from)
            .collect();
        self.accept_scanned_files(paths);
    }

    /// Marks the confirmed job Ready and, when it is still the one on Track
    /// Config, moves on. Edits made since the request stay unconfirmed.
    fn tracks_applied(&mut self, applied: &Value) {
        let remote = &mut self.session;
        let Some(sent) = remote.tracks_in_flight.take() else {
            return;
        };
        let index = remote.ids.iter().position(|&other| other == sent.id);
        if let Some(job) = index.and_then(|index| self.queue.jobs.get_mut(index))
            && matches!(job.status, JobStatus::AwaitingConfig)
        {
            job.status = JobStatus::Ready;
        }
        for (id, replaced) in sent.replaces.iter().flatten() {
            if self
                .track_drafts
                .get(id)
                .is_some_and(|draft| draft.edited == *replaced)
            {
                self.track_drafts.remove(id);
            }
        }
        if let Some(draft) = self.track_drafts.get_mut(&sent.id) {
            draft.original.clone_from(&sent.choices);
            if draft.edited == draft.original {
                self.track_drafts.remove(&sent.id);
            }
        }
        if let Some((_, original)) = self
            .track_baseline
            .as_mut()
            .filter(|(open, _)| *open == sent.id)
        {
            *original = sent.choices;
        }
        // Applying to all makes the other files ready to encode.
        let edited_since = sent.replaces.is_some() && !self.track_drafts.is_empty();
        if self.current_screen != Screen::TrackConfig {
            if edited_since {
                self.set_timed_message(t(self.config.language, Msg::TracksNotConfirmed), 5);
            }
            return;
        }
        if self.open_track_draft().is_some() {
            self.set_timed_message(t(self.config.language, Msg::TracksNotConfirmed), 5);
        } else if sent.replaces.is_some() {
            let count = applied["applied"].as_u64().unwrap_or(1);
            let message =
                t(self.config.language, Msg::TracksApplied).replace("{n}", &count.to_string());
            self.navigate_to_queue();
            self.set_timed_success(&message, 4);
        } else if index == Some(self.queue.config_job_index) {
            self.advance_track_config();
        }
    }

    /// Mirrors a daemon snapshot newer than the last one applied, keeping the
    /// job open on Track Config and the jobs pending on File Confirm.
    #[allow(clippy::too_many_lines)]
    fn apply_snapshot(&mut self, snapshot: &crate::daemon::client::RemoteSnapshot) {
        let remote = &mut self.session;
        let restarted = remote.follow_instance(snapshot);
        let stale = remote.version_mismatch.is_some() || snapshot.taken_ms < remote.last_taken_ms;
        if restarted {
            self.leave_previous_run();
            if let Some(kept) = &snapshot.unreadable_queue {
                let msg = t(self.config.language, Msg::QueueUnreadable).replace("{path}", kept);
                self.set_message(&msg);
            }
        }
        let remote = &mut self.session;
        if stale {
            return;
        }
        remote.token_rejected = false;
        // Choices made for another codec no longer apply.
        let codec_changed =
            std::mem::replace(&mut remote.live_codec, snapshot.live_codec) != snapshot.live_codec;
        if codec_changed {
            self.track_drafts.clear();
            self.track_baseline = None;
        }
        let editing = (self.current_screen == Screen::TrackConfig)
            .then(|| {
                let index = self.queue.config_job_index;
                Some((*remote.ids.get(index)?, self.queue.jobs.get(index)?.clone()))
            })
            .flatten();
        let cursor_id = remote.ids.get(self.queue_cursor).copied();
        let rip_removal = match self.confirm_dialog {
            Some((ConfirmAction::RemoveRip(index), selected)) => {
                Some((remote.ids.get(index).copied(), selected))
            }
            _ => None,
        };
        let (queue, ids) = snapshot.queue_state();
        self.queue = queue;
        remote.ids = ids;
        remote.last_taken_ms = snapshot.taken_ms;
        remote.disc_active = snapshot.disc.active;
        remote.codec_support = snapshot.codec_support;
        let was_encoding = std::mem::replace(&mut remote.was_encoding, snapshot.encoding_active);
        let position = |id: Option<u64>| id.and_then(|id| remote.ids.iter().position(|&o| o == id));
        if let Some(index) = position(cursor_id) {
            self.queue_cursor = index;
        } else if self.current_screen == Screen::Queue {
            // A replacement row must start at the beginning of its own details.
            self.detail_scroll = 0;
        }
        if let Some((id, selected)) = rip_removal {
            self.confirm_dialog =
                position(id).map(|index| (ConfirmAction::RemoveRip(index), selected));
        }
        if self.current_screen == Screen::FileConfirm {
            self.batch_start = self.queue.jobs.len();
            self.queue.jobs.extend(remote.pending.iter().cloned());
        }
        let edited_index = editing.map(|(id, job)| {
            let index = remote.ids.iter().position(|&other| other == id);
            if let Some(index) = index {
                if !codec_changed {
                    let EncodingJob { status, target, .. } = self.queue.jobs[index].clone();
                    self.queue.jobs[index] = EncodingJob {
                        status,
                        target,
                        ..job
                    };
                }
                self.queue.config_job_index = index;
            }
            index
        });

        self.mirror_disc(&snapshot.disc);
        self.encoding_active = snapshot.encoding_active;
        self.restore_track_drafts();

        if codec_changed && matches!(edited_index, Some(Some(_))) {
            self.reset_track_config_cursor();
        }
        if edited_index == Some(None) {
            let lang = self.config.language;
            self.set_timed_error(t(lang, Msg::JobRemovedByDaemon), 5);
            self.queue.config_job_index = self.queue_cursor;
            self.navigate_to_queue();
        }
        self.dismiss_lapsed_question();
        if was_encoding && !snapshot.encoding_active && self.follows_background_work() {
            self.navigate_to_finish();
        }
        let analyzing = self.analysis_active();
        let was_analyzing = std::mem::replace(&mut self.session.was_analyzing, analyzing);
        if was_analyzing
            && !restarted
            && !analyzing
            && !self.encoding_active
            && self.follows_background_work()
            && self.current_screen != Screen::TrackConfig
            && self.has_jobs_awaiting_config()
        {
            self.configure_next_job();
        }
        let last_job = self.queue.jobs.len().saturating_sub(1);
        self.queue_cursor = self.queue_cursor.min(last_job);
        self.finish_cursor = self.finish_cursor.min(last_job);
        self.disc_cursor = self
            .disc_cursor
            .min(self.disc_titles.len().saturating_sub(1));
        self.disc_drive_cursor = self.disc_drive_cursor.min(self.disc_drives.len());
    }

    /// Closes the confirm dialogs about queue jobs and leaves Track
    /// configuration for the Queue, discarding unconfirmed track choices, with
    /// a message.
    fn leave_previous_run(&mut self) {
        if self
            .confirm_dialog
            .is_some_and(|(action, _)| action.names_queue_jobs())
        {
            self.confirm_dialog = None;
        }
        let editing = self.current_screen == Screen::TrackConfig;
        if editing || !self.track_drafts.is_empty() {
            let lang = self.config.language;
            self.set_timed_error(t(lang, Msg::DaemonRestartedEditDiscarded), 5);
        }
        // Another run gives the same ids to other jobs.
        self.track_drafts.clear();
        self.track_baseline = None;
        if editing {
            self.navigate_to_queue();
        }
    }

    /// Mirrors the daemon's disc drives, titles, source and run state.
    fn mirror_disc(&mut self, disc: &crate::daemon::client::RemoteDisc) {
        self.disc_drives.clone_from(&disc.drives);
        self.disc_titles.clone_from(&disc.titles);
        self.disc_source.clone_from(&disc.scanned_source);
        self.disc_state = if let Some(error) = &disc.error {
            DiscState::Failed(error.clone())
        } else if disc.scanning {
            DiscState::Scanning
        } else if disc.active {
            DiscState::Ready
        } else if disc.listing {
            DiscState::Discovering
        } else {
            DiscState::Ready
        };
    }

    #[allow(clippy::too_many_lines)]
    fn with_config(config: AppConfig, session: RemoteSession) -> Self {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map_or_else(
                    || {
                        if cfg!(windows) {
                            PathBuf::from("C:\\")
                        } else {
                            PathBuf::from("/")
                        }
                    },
                    PathBuf::from,
                )
        });
        let list_state = ListState::default().with_selected(Some(0));

        let deps = DependencyStatus::check();
        let vmaf_deps = DependencyStatus::vmaf_available();
        let opus_deps = DependencyStatus::libopus_available();
        let encoder_name = config.encoder.ffmpeg_name();
        // Whether an experimental encoder works is for the daemon to say.
        let encoder_deps = config.encoder.codec().is_experimental()
            || DependencyStatus::encoder_available(encoder_name);

        info!("Using encoder: {}", config.encoder);

        let (message, message_kind) = if encoder_deps {
            (None, MessageKind::Info)
        } else {
            (
                Some(t(config.language, Msg::EncoderUnavailable).to_string()),
                MessageKind::Warning,
            )
        };

        let color_depth = ColorDepth::detect();
        let appearance = Appearance::default();
        Self {
            palette: appearance.theme.palette(color_depth),
            saved_appearance: appearance.clone(),
            appearance,
            color_depth,
            pending_settings: None,
            current_screen: Screen::Home,
            should_quit: false,
            selection_mode: SelectionMode::File,
            current_dir,
            dir_entries: Vec::new(),
            explorer_return: None,
            explorer_opening: false,
            explorer_requests: 0,
            show_hidden: false,
            explorer_search: None,
            explorer_index: 0,
            explorer_list_state: list_state,
            queue: QueueState::new(),
            queue_cursor: 0,
            queue_offset: 0,
            track_focus: TrackFocus::Audio,
            audio_cursor: 0,
            subtitle_cursor: 0,
            audio_list_state: list_state,
            subtitle_list_state: list_state,
            home_index: 0,
            selected_files: Vec::new(),
            batch_start: 0,
            file_confirm_scroll: 0,
            file_confirm_list_state: list_state,
            disc_drives: Vec::new(),
            disc_drive_cursor: 0,
            disc_drive_list_state: list_state,
            disc_titles: Vec::new(),
            disc_cursor: 0,
            disc_list_state: list_state,
            disc_selected: Vec::new(),
            disc_state: DiscState::Ready,
            disc_source: None,
            encoding_active: false,
            deps,
            vmaf_deps,
            opus_deps,
            encoder_deps,
            message,
            message_kind,
            message_expiry: (!encoder_deps)
                .then(|| Instant::now() + std::time::Duration::from_secs(8)),
            confirm_dialog: None,
            dv_dialog: None,
            detail_scroll: 0,
            track_drafts: HashMap::new(),
            track_baseline: None,
            config_selected: 0,
            config_list_state: ListState::default(),
            config_edit_buffer: None,
            config_edit_cursor: 0,
            custom_presets: None,
            saved_custom_presets: None,
            saved_config: config.clone(),
            deps_report: Vec::new(),
            deps_selected: 0,
            deps_list_state: ListState::default(),
            help_open: false,
            config,
            finish_cursor: 0,
            finish_list_state: list_state,
            session,
        }
    }

    // Message handling

    pub fn set_message(&mut self, msg: &str) {
        self.set_message_kind(msg, MessageKind::Warning, None);
    }

    pub fn set_info_message(&mut self, msg: &str) {
        self.set_message_kind(msg, MessageKind::Info, None);
    }

    pub fn set_timed_success(&mut self, msg: &str, secs: u64) {
        self.set_message_kind(msg, MessageKind::Success, Some(secs));
    }

    pub fn set_timed_error(&mut self, msg: &str, secs: u64) {
        self.set_message_kind(msg, MessageKind::Error, Some(secs));
    }

    fn set_message_kind(&mut self, msg: &str, kind: MessageKind, secs: Option<u64>) {
        self.message = Some(msg.to_string());
        self.message_kind = kind;
        self.message_expiry =
            secs.map(|secs| Instant::now() + std::time::Duration::from_secs(secs));
    }

    pub fn set_timed_message(&mut self, msg: &str, secs: u64) {
        self.set_message_kind(msg, MessageKind::Warning, Some(secs));
    }

    pub fn clear_message(&mut self) {
        self.message = None;
        self.message_expiry = None;
    }

    pub fn tick_message(&mut self) {
        if let Some(expiry) = self.message_expiry
            && Instant::now() >= expiry
        {
            self.clear_message();
        }
    }

    // Navigation

    pub fn navigate_to_home(&mut self) {
        self.current_screen = Screen::Home;
        self.home_index = 0;
        self.selected_files.clear();
    }

    pub fn navigate_to_explorer(&mut self, select_folder: bool, recursive: bool) {
        self.selection_mode = if !select_folder {
            SelectionMode::File
        } else if recursive {
            SelectionMode::FolderRecursive
        } else {
            SelectionMode::Folder
        };
        self.refresh_dir_entries();
        self.current_screen = Screen::FileExplorer;
    }

    /// Open the explorer in folder mode for the selected path setting,
    /// starting at `start` when it is a directory.
    pub fn browse_for_setting(&mut self, start: Option<&str>) {
        if let Some(dir) = start.map(PathBuf::from).filter(|dir| dir.is_dir()) {
            self.current_dir = dir;
        }
        self.selection_mode = SelectionMode::SettingFolder;
        self.refresh_dir_entries();
        self.current_screen = Screen::FileExplorer;
    }

    pub fn navigate_to_track_config(&mut self, index: usize) {
        self.queue.config_job_index = index;
        self.reset_track_config_cursor();
        self.current_screen = Screen::TrackConfig;
    }

    // Dolby Vision dialog

    /// Open the DV-mode dialog if the job at `config_job_index` is a Dolby
    /// Vision source that still needs a decision. On hardware encoders, which
    /// cannot write the DV RPU, the job resolves to HDR10 without a dialog.
    pub fn maybe_open_dv_dialog(&mut self) {
        self.dv_dialog = None;

        let Some(job) = self.current_config_job() else {
            return;
        };
        let Some(meta) = job.metadata.as_ref() else {
            return;
        };
        // A choice to keep Dolby Vision may predate a switch to a hardware encoder.
        let svt = self.saved_config.encoder == Encoder::SvtAv1;
        let decided = match job.dv_mode {
            None => false,
            Some(DvMode::KeepDolbyVision) => svt,
            Some(DvMode::ToHdr10) => true,
        };
        if job.remux_only || decided || meta.hdr_type != HdrType::DolbyVision {
            return;
        }

        if svt {
            let recommended = DvMode::recommended_for(meta.dv_profile);
            self.dv_dialog = Some(dv_mode_index(recommended));
        } else if let Some(job) = self.current_config_job_mut() {
            job.dv_mode = Some(DvMode::ToHdr10);
        }
    }

    /// Re-open the DV-mode dialog from the track config screen ('d' key).
    pub fn reopen_dv_dialog(&mut self) {
        let Some(job) = self.current_config_job() else {
            return;
        };
        if job.remux_only {
            return;
        }
        let Some(meta) = job.metadata.as_ref() else {
            return;
        };
        if meta.hdr_type != HdrType::DolbyVision {
            return;
        }
        if self.saved_config.encoder != Encoder::SvtAv1 {
            let msg = t(self.config.language, Msg::DvRequiresSvt);
            self.set_timed_message(msg, 3);
            return;
        }
        let current = job
            .dv_mode
            .unwrap_or_else(|| DvMode::recommended_for(meta.dv_profile));
        self.dv_dialog = Some(dv_mode_index(current));
    }

    /// Apply the selected DV mode to the current job and close the dialog.
    pub fn confirm_dv_dialog(&mut self) {
        if let Some(sel) = self.dv_dialog.take()
            && let Some(job) = self.current_config_job_mut()
        {
            job.dv_mode = Some(if sel == 0 {
                DvMode::KeepDolbyVision
            } else {
                DvMode::ToHdr10
            });
        }
    }

    /// Close the dialog with the recommended default (Esc).
    pub fn dismiss_dv_dialog(&mut self) {
        if self.dv_dialog.take().is_some() {
            let profile = self
                .current_config_job()
                .and_then(|j| j.metadata.as_ref())
                .and_then(|m| m.dv_profile);
            if let Some(job) = self.current_config_job_mut() {
                job.dv_mode.get_or_insert(DvMode::recommended_for(profile));
            }
        }
    }

    /// Reset track focus/cursors to match the job now at `config_job_index`.
    fn reset_track_config_cursor(&mut self) {
        let audio_count = self
            .current_config_job()
            .map_or(0, |j| j.audio_tracks.len());
        let subtitle_count = self
            .current_config_job()
            .map_or(0, |j| j.subtitle_tracks.len());
        self.track_focus = if audio_count > 0 {
            TrackFocus::Audio
        } else if subtitle_count > 0 {
            TrackFocus::Subtitle
        } else {
            TrackFocus::Confirm
        };
        self.audio_cursor = 0;
        self.subtitle_cursor = 0;
        self.maybe_open_dv_dialog();
        let index = self.queue.config_job_index;
        self.track_baseline =
            self.daemon_id(index)
                .zip(self.queue.jobs.get(index))
                .map(|(id, job)| {
                    let draft = self.track_drafts.remove(&id);
                    let original = draft.map_or_else(|| TrackChoices::of(job), |d| d.original);
                    (id, original)
                });
    }

    /// Whether finished background work may move the user on: true on the
    /// Queue, Track Config and Finish screens.
    fn follows_background_work(&self) -> bool {
        matches!(
            self.current_screen,
            Screen::Queue | Screen::TrackConfig | Screen::Finish
        )
    }

    pub fn can_return_to_queue(&self) -> bool {
        !self.queue.jobs.is_empty() || self.work_active()
    }

    pub fn navigate_to_queue(&mut self) {
        self.keep_track_draft();
        if self.current_screen == Screen::TrackConfig {
            self.queue_cursor = self.queue.config_job_index;
        }
        let last = self.queue.jobs.len().saturating_sub(1);
        self.queue_cursor = self.queue_cursor.min(last);
        self.detail_scroll = 0;
        self.current_screen = Screen::Queue;
    }

    pub fn can_navigate_to_finish(&self) -> bool {
        !self.queue.jobs.is_empty() && !self.work_active() && self.queue.all_completed()
    }

    pub fn navigate_to_finish(&mut self) {
        if !self.can_navigate_to_finish() {
            return;
        }
        self.dismiss_stale_cancel_confirm();
        self.finish_cursor = 0;
        self.detail_scroll = 0;
        self.current_screen = Screen::Finish;
    }

    /// Drop cancel confirms once the matching work is idle. Enter and y then
    /// no longer cancel finished work after auto-navigation to Finish.
    pub fn dismiss_stale_cancel_confirm(&mut self) {
        if self
            .confirm_dialog
            .is_some_and(|(action, _)| self.cancel_is_stale(action))
        {
            self.confirm_dialog = None;
        }
    }

    /// Close a question about one file once it no longer applies.
    fn dismiss_lapsed_question(&mut self) {
        if self
            .confirm_dialog
            .is_some_and(|(action, _)| action.names_one_file() && self.cancel_is_stale(action))
        {
            self.confirm_dialog = None;
        }
    }

    /// Whether `action` no longer applies: the work it stops has finished, or
    /// no other file waits for its tracks.
    pub fn cancel_is_stale(&self, action: ConfirmAction) -> bool {
        match action {
            ConfirmAction::CancelEncoding => !self.encoding_active,
            ConfirmAction::CancelAnalysis => !self.analysis_active(),
            ConfirmAction::CancelDisc => !self.disc_operation_active(),
            ConfirmAction::SkipFile(id) => self.encoding_id() != Some(id),
            ConfirmAction::ApplyToRemaining(id) => {
                self.open_job_id() != Some(id) || self.other_waiting_jobs().is_empty()
            }
            _ => false,
        }
    }

    pub fn navigate_to_configuration(&mut self) {
        self.send_to_daemon(ClientRequest::SettingsAccess);
        self.send_to_daemon(ClientRequest::SettingsGet);
        self.config_selected = 0;
        self.config_list_state = ListState::default();
        self.current_screen = Screen::Configuration;
    }

    /// Refresh the prerequisite report and open the Dependencies screen.
    pub fn navigate_to_dependencies(&mut self) {
        self.deps_report = crate::utils::dependency_report();
        self.deps_report
            .extend(crate::ui::config_screen::CODEC_ROWS);
        self.deps_selected = 0;
        self.deps_list_state = ListState::default();
        self.current_screen = Screen::Dependencies;
    }

    pub fn navigate_to_file_confirm(&mut self) {
        self.file_confirm_scroll = 0;
        self.current_screen = Screen::FileConfirm;
    }

    pub fn disc_operation_active(&self) -> bool {
        self.session.disc_active
    }

    /// Pending file-confirmation drafts are not in the daemon's queue yet.
    pub fn analysis_active(&self) -> bool {
        self.queue
            .jobs
            .iter()
            .take(self.session.ids.len())
            .any(|job| job.status.awaits_analysis())
    }

    /// Whether a disc operation runs and is not already being cancelled.
    pub fn can_cancel_disc(&self) -> bool {
        self.disc_operation_active() && self.disc_state != DiscState::Cancelling
    }

    pub fn work_active(&self) -> bool {
        self.encoding_active || self.analysis_active() || self.disc_operation_active()
    }

    /// Move the queue list cursor up (`forward = false`) or down (`forward =
    /// true`), clamped within the job list bounds.
    pub fn queue_move_cursor(&mut self, forward: bool) {
        self.queue_cursor = step_cursor(self.queue_cursor, self.queue.jobs.len(), forward);
        self.detail_scroll = 0;
    }

    pub fn queue_move_selected_up(&self) {
        if let Some(id) = self.daemon_id(self.queue_cursor) {
            self.send_to_daemon(ClientRequest::MoveUp(id));
        }
    }

    /// Move the Finish screen results-list cursor up (`forward = false`) or
    /// down (`forward = true`), clamped within the job list bounds.
    pub fn finish_move_cursor(&mut self, forward: bool) {
        self.finish_cursor = step_cursor(self.finish_cursor, self.queue.jobs.len(), forward);
        self.detail_scroll = 0;
    }

    // File explorer

    /// Keep the current rows until the listing arrives.
    pub fn refresh_dir_entries(&mut self) {
        self.explorer_opening = false;
        self.explorer_return = None;
        self.explorer_search = None;
        self.browse(&self.current_dir.clone());
    }

    fn browse(&mut self, folder: &Path) {
        self.explorer_requests += 1;
        self.send_to_daemon(ClientRequest::Browse {
            path: folder.to_string_lossy().into_owned(),
            show_hidden: self.show_hidden,
        });
    }

    /// Open `folder` once the daemon has listed it, highlighting `name` there.
    fn open_directory(&mut self, folder: &Path, name: Option<OsString>) {
        if self.explorer_requests > 0 {
            return;
        }
        self.explorer_opening = true;
        self.explorer_return = name;
        self.browse(folder);
    }

    /// Show or hide hidden entries, keeping the highlighted one.
    pub fn toggle_hidden(&mut self) {
        if self.explorer_requests > 0 {
            return;
        }
        self.show_hidden = !self.show_hidden;
        self.refresh_dir_entries();
        let entry = self.dir_entries.get(self.explorer_index);
        self.explorer_return = entry.and_then(|entry| entry.path.file_name().map(Into::into));
    }

    pub fn explorer_move_to(&mut self, row: usize) {
        self.explorer_index = row;
        self.explorer_list_state.select(Some(row));
    }

    pub fn explorer_move_up(&mut self) {
        let len = self.dir_entries.len();
        self.explorer_move_to(step_cursor(self.explorer_index, len, false));
    }

    pub fn explorer_move_down(&mut self) {
        let len = self.dir_entries.len();
        self.explorer_move_to(step_cursor(self.explorer_index, len, true));
    }

    pub fn start_explorer_search(&mut self) {
        self.explorer_search = Some((String::new(), self.explorer_index));
    }

    /// End the search, returning to the row it started from unless `keep`.
    pub fn end_explorer_search(&mut self, keep: bool) {
        if let Some((_, start)) = self.explorer_search.take()
            && !keep
        {
            self.explorer_move_to(start);
        }
    }

    /// Change the search text and highlight its first match from the row the
    /// search started at. Without a match the cursor stays.
    pub fn edit_explorer_search(&mut self, edit: impl FnOnce(&mut String)) {
        let Some((text, start)) = &mut self.explorer_search else {
            return;
        };
        edit(text);
        let start = *start;
        if text.is_empty() {
            self.explorer_move_to(start);
        } else if let Some(row) = self.explorer_match(start, true) {
            self.explorer_move_to(row);
        }
    }

    /// Highlight the next or previous match, wrapping around.
    pub fn step_explorer_search(&mut self, forward: bool) {
        let len = self.dir_entries.len();
        if len == 0 {
            return;
        }
        let from = self.explorer_index + if forward { 1 } else { len - 1 };
        if let Some(row) = self.explorer_match(from % len, forward) {
            self.explorer_move_to(row);
        }
    }

    /// The first row from `start` on, wrapping, whose name contains the
    /// search text in any letter case.
    fn explorer_match(&self, start: usize, forward: bool) -> Option<usize> {
        let (text, _) = self.explorer_search.as_ref()?;
        let text = text.to_lowercase();
        let len = self.dir_entries.len();
        (0..len)
            .map(|step| (start + if forward { step } else { len - step }) % len)
            .find(|&row| {
                let entry = &self.dir_entries[row];
                !entry.is_parent() && entry.name().to_lowercase().contains(&text)
            })
    }

    /// Toggle a file in the multi-select list
    pub fn toggle_file_selection(&mut self) {
        if self.dir_entries.is_empty() {
            return;
        }

        let entry = self.dir_entries[self.explorer_index].clone();
        if entry.is_parent() || entry.is_dir || !is_video_file(&entry.path) {
            return;
        }
        let selected = entry.path;

        if let Some(pos) = self.selected_files.iter().position(|f| f == &selected) {
            self.selected_files.remove(pos);
        } else {
            self.selected_files.push(selected);
        }
    }

    /// Confirm the queued files from the confirmation screen and start analysis
    pub fn confirm_queued_files(&mut self) {
        self.selected_files.clear();
        self.analyze_jobs();
    }

    /// Take the highlighted file off the review list. A trimmed folder is
    /// added file by file, so that the daemon does not find the file again.
    pub fn remove_reviewed_file(&mut self) {
        let row = self.file_confirm_scroll;
        if row >= self.session.pending.len() || self.batch_start + row >= self.queue.jobs.len() {
            return;
        }
        self.session.pending.remove(row);
        self.queue.jobs.remove(self.batch_start + row);
        self.session.pending_folder = None;
        self.file_confirm_scroll = row.min(self.session.pending.len().saturating_sub(1));
        if self.session.pending.is_empty() {
            self.cancel_file_confirm();
        }
    }

    /// Navigate back from file confirm to the explorer
    pub fn cancel_file_confirm(&mut self) {
        self.session.pending.clear();
        self.session.pending_folder = None;
        let batch_start = self.batch_start.min(self.queue.jobs.len());
        if self.selection_mode == SelectionMode::File {
            self.selected_files = self.queue.jobs[batch_start..]
                .iter()
                .map(|j| j.path.clone())
                .collect();
        }
        self.queue.jobs.truncate(batch_start);
        self.current_screen = Screen::FileExplorer;
    }

    pub fn enter_directory(&mut self) {
        if self.dir_entries.is_empty() {
            return;
        }

        let entry = self.dir_entries[self.explorer_index].clone();

        if entry.is_parent() {
            let left = self.current_dir.file_name().map(Into::into);
            if let Some(parent) = self.current_dir.parent().map(Path::to_path_buf) {
                self.open_directory(&parent, left);
            }
        } else if entry.is_dir {
            self.open_directory(&entry.path, None);
        }
    }

    pub fn select_explorer_entry(&mut self) {
        if self.dir_entries.is_empty() {
            return;
        }

        let entry = self.dir_entries[self.explorer_index].clone();
        let selected = entry.path.clone();

        match self.selection_mode {
            SelectionMode::File => {
                if entry.is_parent() || entry.is_dir {
                    self.enter_directory();
                } else if is_video_file(&selected) {
                    if self.selected_files.is_empty() {
                        if self.append_jobs(vec![selected]) {
                            self.analyze_jobs();
                        }
                    } else if self.append_jobs(self.selected_files.clone()) {
                        self.navigate_to_file_confirm();
                    }
                }
            }
            SelectionMode::DiscFolder => {
                // The highlighted folder or image, or the open folder from any
                // other row.
                let target =
                    if !entry.is_parent() && (entry.is_dir || crate::disc::is_iso(&selected)) {
                        selected
                    } else {
                        self.current_dir.clone()
                    };
                self.scan_disc_folder(&target);
            }
            SelectionMode::SettingFolder => {
                let folder = if entry.is_dir && !entry.is_parent() {
                    selected
                } else {
                    self.current_dir.clone()
                };
                let value = folder.to_string_lossy().into_owned();
                self.config_edit_cursor = value.chars().count();
                self.config_edit_buffer = Some(value);
                self.current_screen = Screen::Configuration;
            }
            SelectionMode::Folder | SelectionMode::FolderRecursive => {
                // The highlighted subfolder, or the open folder from any other row.
                let folder = if entry.is_dir && !entry.is_parent() {
                    selected
                } else {
                    self.current_dir.clone()
                };
                let recursive = self.selection_mode == SelectionMode::FolderRecursive;
                self.scan_folder(&folder, recursive);
            }
        }
    }

    fn scan_folder(&mut self, folder: &Path, recursive: bool) {
        let scanning = t(self.config.language, Msg::ScanningFiles);
        let remote = &mut self.session;
        if remote.pending_folder.is_some() {
            return;
        }
        let path = folder.to_string_lossy().into_owned();
        let mode = if recursive {
            "folder_recursive"
        } else {
            "folder"
        };
        remote.pending_folder = Some((path.clone(), mode));
        let _ = remote
            .requests
            .send(ClientRequest::AddPreview { path, mode });
        self.set_info_message(scanning);
    }

    pub fn folder_scan_active(&self) -> bool {
        self.session.pending_folder.is_some()
    }

    pub fn cancel_folder_scan(&mut self) {
        let remote = &mut self.session;
        if remote.pending_folder.take().is_some() {
            remote.cancelled_previews += 1;
        }
        self.clear_message();
    }

    /// Queue the files a folder scan found: one goes straight to analysis,
    /// several to the confirmation screen.
    fn accept_scanned_files(&mut self, paths: Vec<PathBuf>) {
        self.clear_message();
        if paths.is_empty() {
            self.session.pending_folder = None;
            let msg = t(self.config.language, Msg::NoVideoFiles);
            self.set_message(msg);
        } else if self.append_jobs(paths) {
            if self.queue.jobs.len() - self.batch_start == 1 {
                self.analyze_jobs();
            } else {
                self.navigate_to_file_confirm();
            }
        }
    }

    /// Keep unconfirmed jobs separate from the daemon's snapshot.
    fn append_jobs(&mut self, paths: Vec<PathBuf>) -> bool {
        self.session.pending = paths.into_iter().map(EncodingJob::new).collect();
        self.batch_start = self.queue.jobs.len();
        self.queue.jobs.extend(self.session.pending.iter().cloned());
        !self.session.pending.is_empty()
    }

    fn analyze_jobs(&mut self) {
        let remote = &mut self.session;
        let pending = std::mem::take(&mut remote.pending);
        let request = match remote.pending_folder.take() {
            Some((path, mode)) => ClientRequest::AddFolder { path, mode },
            None => ClientRequest::Add {
                paths: pending
                    .iter()
                    .map(|job| job.path.to_string_lossy().into_owned())
                    .collect(),
            },
        };
        let _ = remote.requests.send(request);
        self.queue.jobs.truncate(self.batch_start);
        self.navigate_to_queue();
    }

    /// Cancel every outstanding probe, keeping analysed jobs and concurrent
    /// work. No-op once the analysis round has ended.
    pub fn cancel_analysis(&self) {
        self.send_to_daemon(ClientRequest::CancelAnalysis);
    }

    // Track configuration

    pub fn current_config_job(&self) -> Option<&EncodingJob> {
        self.queue.jobs.get(self.queue.config_job_index)
    }

    /// The job at `config_job_index`, while it still accepts track changes.
    pub fn current_config_job_mut(&mut self) -> Option<&mut EncodingJob> {
        if !self.is_track_configurable(self.queue.config_job_index) {
            return None;
        }
        self.queue.jobs.get_mut(self.queue.config_job_index)
    }

    /// Whether the job at `index` accepts track changes: awaiting them, or
    /// ready and not being encoded.
    pub fn is_track_configurable(&self, index: usize) -> bool {
        self.queue
            .jobs
            .get(index)
            .is_some_and(|job| match job.status {
                JobStatus::AwaitingConfig => true,
                JobStatus::Ready => !self.encoding_active || index != self.queue.current_job_index,
                _ => false,
            })
    }

    /// Whether some track choices exist only in this TUI.
    pub fn has_track_drafts(&self) -> bool {
        !self.track_drafts.is_empty() || self.open_track_draft().is_some()
    }

    /// The open job's id and choices, when they differ from the daemon's.
    fn open_track_draft(&self) -> Option<(u64, TrackDraft)> {
        let (id, original) = self.track_baseline.as_ref()?;
        let index = self.queue.config_job_index;
        if self.daemon_id(index) != Some(*id) || !self.is_track_configurable(index) {
            return None;
        }
        let edited = TrackChoices::of(self.queue.jobs.get(index)?);
        (edited != *original).then(|| {
            let original = original.clone();
            (*id, TrackDraft { original, edited })
        })
    }

    /// Set the open job's unconfirmed choices aside before leaving it.
    fn keep_track_draft(&mut self) {
        let draft = self.open_track_draft();
        self.track_baseline = None;
        let Some((id, draft)) = draft else {
            return;
        };
        self.track_drafts.insert(id, draft);
        let ready = self
            .current_config_job()
            .is_some_and(|job| matches!(job.status, JobStatus::Ready));
        let sent = self
            .session
            .tracks_in_flight
            .as_ref()
            .is_some_and(|sent| sent.id == id && sent.choices == self.track_drafts[&id].edited);
        // A refused request has already explained itself.
        let refused = self.message.is_some() && self.message_kind == MessageKind::Error;
        if ready && !sent && !refused {
            self.set_timed_message(t(self.config.language, Msg::TracksNotConfirmed), 5);
        }
    }

    /// Put drafts back on the jobs of a new snapshot. Drop those the daemon
    /// already has and those whose job is gone or no longer accepts changes.
    fn restore_track_drafts(&mut self) {
        let mut drafts = std::mem::take(&mut self.track_drafts);
        let output = self.saved_config.output.clone();
        drafts.retain(|id, draft| {
            let index = self.session.ids.iter().position(|other| other == id);
            let Some(index) = index.filter(|&index| self.is_track_configurable(index)) else {
                return false;
            };
            let job = &mut self.queue.jobs[index];
            if TrackChoices::of(job) == draft.edited {
                return false;
            }
            let moved = job.remux_only != draft.edited.remux_only;
            job.track_selection.clone_from(&draft.edited.selection);
            job.remux_only = draft.edited.remux_only;
            job.dv_mode = draft.edited.dv_mode;
            if moved {
                job.generate_output_path(&output, self.session.live_codec);
            }
            true
        });
        if !drafts.is_empty() {
            crate::queue::make_output_paths_unique(&mut self.queue.jobs);
        }
        self.track_drafts = drafts;
    }

    pub fn confirm_track_config(&mut self) {
        self.send_track_selection(false);
    }

    /// Open the next job awaiting its tracks, wrapping around to earlier
    /// jobs, or the queue when none is left.
    fn advance_track_config(&mut self) {
        let len = self.queue.jobs.len();
        let next_index = (1..=len)
            .map(|k| (self.queue.config_job_index + k) % len)
            .find(|&i| matches!(self.queue.jobs[i].status, JobStatus::AwaitingConfig));

        if let Some(idx) = next_index {
            self.queue.config_job_index = idx;
            self.reset_track_config_cursor();
        } else {
            self.navigate_to_queue();
        }
    }

    /// Sends the current job's track choices to the daemon, once per reply.
    fn send_track_selection(&mut self, apply_to_remaining: bool) {
        let index = self.queue.config_job_index;
        if !self.is_track_configurable(index) {
            return;
        }
        let id = self.daemon_id(index);
        let remote = &mut self.session;
        let (Some(id), Some(job)) = (id, self.queue.jobs.get(index)) else {
            return;
        };
        if remote.tracks_in_flight.is_some() {
            return;
        }
        let selection = &job.track_selection;
        let body = json!({
            "id": id,
            "audio_indices": selection.audio_indices,
            "audio_to_opus": selection.audio_to_opus,
            "subtitle_indices": selection.subtitle_indices,
            "remux_only": job.remux_only,
            "dv_mode": job.dv_mode.map(crate::daemon::api::dv_mode_name),
            "apply_to_remaining": apply_to_remaining,
            "target": job.codec(remote.live_codec),
        });
        remote.tracks_in_flight = Some(SentTracks {
            id,
            choices: TrackChoices::of(job),
            replaces: apply_to_remaining.then(|| {
                let jobs = remote.ids.iter().zip(&self.queue.jobs);
                jobs.filter(|(_, job)| matches!(job.status, JobStatus::AwaitingConfig))
                    .filter_map(|(id, _)| Some((*id, self.track_drafts.get(id)?.edited.clone())))
                    .collect()
            }),
        });
        let _ = remote.requests.send(ClientRequest::SetTracks(body));
    }

    /// The daemon id of the job open in Track configuration.
    pub fn open_job_id(&self) -> Option<u64> {
        self.daemon_id(self.queue.config_job_index)
    }

    /// Whether the job on the track screen is to be encoded with an
    /// experimental codec: it takes no remux and each file is confirmed alone.
    pub fn configures_experimental(&self) -> bool {
        self.current_config_job()
            .is_some_and(|job| job.codec(self.session.live_codec).is_experimental())
    }

    /// The jobs still awaiting their tracks, besides the one being configured.
    /// None once that one can no longer be configured, or when its codec takes
    /// one job at a time.
    pub fn other_waiting_jobs(&self) -> Vec<&EncodingJob> {
        let open = self.queue.config_job_index;
        if self.current_screen != Screen::TrackConfig
            || !self.is_track_configurable(open)
            || self.configures_experimental()
        {
            return Vec::new();
        }
        let jobs = self.queue.jobs.iter().enumerate();
        jobs.filter(|(index, job)| {
            *index != open && matches!(job.status, JobStatus::AwaitingConfig)
        })
        .map(|(_, job)| job)
        .collect()
    }

    /// Apply the current job's track choices to every job still awaiting its
    /// tracks, matching tracks by position, then confirm the current job.
    pub fn apply_track_config_to_remaining(&mut self) {
        self.send_track_selection(true);
    }

    /// Move to the previous (`forward = false`) or next (`forward = true`)
    /// configurable job in the batch, skipping jobs that never get a track
    /// config step (errored or skipped during analysis). No-op at either end.
    pub fn step_track_config_job(&mut self, forward: bool) {
        let len = self.queue.jobs.len();
        if len == 0 {
            return;
        }

        let mut idx = self.queue.config_job_index;
        loop {
            let next = if forward {
                idx.checked_add(1)
            } else {
                idx.checked_sub(1)
            };
            let Some(next) = next.filter(|&i| i < len) else {
                return;
            };
            idx = next;

            if self.is_track_configurable(idx) {
                self.keep_track_draft();
                self.queue.config_job_index = idx;
                self.reset_track_config_cursor();
                return;
            }
        }
    }

    pub fn cancel_encoding(&self) {
        self.send_to_daemon(ClientRequest::Cancel);
    }

    // Disc ripping

    /// Start drive discovery and open the drive-selection screen.
    pub fn start_disc_flow(&mut self) {
        if self.disc_operation_active() {
            self.navigate_to_queue();
            return;
        }
        self.send_to_daemon(ClientRequest::DiscsList);
        self.disc_state = DiscState::Discovering;
        self.disc_drives.clear();
        self.disc_drive_cursor = 0;
        self.disc_drive_list_state.select(Some(0));
        self.current_screen = Screen::DiscDrives;
    }

    /// Start scanning the drive at `index`, or open the file explorer for the
    /// folder row that follows the last drive.
    pub fn scan_disc(&mut self, index: usize) {
        self.clear_message();
        if index == self.disc_drives.len() {
            self.selection_mode = SelectionMode::DiscFolder;
            self.refresh_dir_entries();
            self.current_screen = Screen::FileExplorer;
            return;
        }
        let Some(drive) = self.disc_drives.get(index) else {
            return;
        };
        self.request_disc_scan(json!({"drive": drive.id}));
    }

    pub fn scan_disc_folder(&mut self, path: &Path) {
        self.request_disc_scan(json!({"folder": path.to_string_lossy()}));
    }

    /// Asks the daemon to scan the disc `body` names and shows the title screen.
    fn request_disc_scan(&mut self, body: Value) {
        self.send_to_daemon(ClientRequest::DiscsScan(body));
        self.disc_titles.clear();
        self.disc_selected.clear();
        self.disc_cursor = 0;
        self.disc_list_state.select(Some(0));
        self.disc_state = DiscState::Scanning;
        self.current_screen = Screen::DiscTitles;
    }

    /// Cursor and row count of the drive or title list on screen.
    pub fn disc_position(&self) -> (usize, usize) {
        if self.current_screen == Screen::DiscDrives {
            (self.disc_drive_cursor, self.disc_drives.len() + 1)
        } else {
            (self.disc_cursor, self.disc_titles.len())
        }
    }

    pub fn disc_move_to(&mut self, row: usize) {
        if self.current_screen == Screen::DiscDrives {
            self.disc_drive_cursor = row;
        } else {
            self.disc_cursor = row;
        }
        self.detail_scroll = 0;
        self.sync_disc_list_state();
    }

    pub fn disc_move_up(&mut self) {
        let (cursor, len) = self.disc_position();
        self.disc_move_to(step_cursor(cursor, len, false));
    }

    pub fn disc_move_down(&mut self) {
        let (cursor, len) = self.disc_position();
        self.disc_move_to(step_cursor(cursor, len, true));
    }

    fn sync_disc_list_state(&mut self) {
        self.disc_drive_list_state
            .select(Some(self.disc_drive_cursor));
        self.disc_list_state.select(Some(self.disc_cursor));
    }

    /// Mark or unmark the title under the cursor.
    pub fn toggle_disc_title(&mut self) {
        self.clear_message();
        let Some(title) = self.disc_titles.get(self.disc_cursor) else {
            return;
        };
        if let Some(pos) = self.disc_selected.iter().position(|id| *id == title.id) {
            self.disc_selected.remove(pos);
        } else {
            self.disc_selected.push(title.id);
        }
    }

    /// Select every title, or clear the selection when all are selected.
    pub fn toggle_all_disc_titles(&mut self) {
        self.clear_message();
        if self.disc_selected.len() == self.disc_titles.len() {
            self.disc_selected.clear();
        } else {
            self.disc_selected = self.disc_titles.iter().map(|title| title.id).collect();
        }
    }

    /// Queue every marked title and start extracting them.
    pub fn start_disc_rip(&mut self) {
        let lang = self.config.language;
        if self.disc_state != DiscState::Ready || self.disc_operation_active() {
            return;
        }
        if self.disc_selected.is_empty() {
            self.set_message(t(lang, Msg::DiscNothingSelected));
            return;
        }
        let body = match &self.disc_source {
            Some(DiscSource::Drive(drive)) => {
                json!({"drive": drive.id, "titles": self.disc_selected})
            }
            Some(DiscSource::Folder(path)) => {
                json!({"folder": path.to_string_lossy(), "titles": self.disc_selected})
            }
            None => return,
        };
        self.send_to_daemon(ClientRequest::DiscsRip(body));
        self.navigate_to_queue();
    }

    /// Esc: cancel whatever is running and step back one screen. A blocked
    /// daemon is left running and the screen steps back.
    pub fn leave_disc_screen(&mut self) {
        self.clear_message();
        if self.disc_operation_active() && !self.daemon_blocked() {
            self.cancel_disc_operation();
            return;
        }
        match self.current_screen {
            Screen::DiscTitles => self.current_screen = Screen::DiscDrives,
            _ => self.navigate_to_home(),
        }
    }

    pub fn cancel_disc_operation(&mut self) {
        if self.disc_operation_active() {
            self.send_to_daemon(ClientRequest::DiscsCancel);
            self.disc_state = DiscState::Cancelling;
        }
    }

    /// Whether any job is still waiting for its tracks to be chosen.
    pub fn has_jobs_awaiting_config(&self) -> bool {
        self.queue
            .jobs
            .iter()
            .any(|job| matches!(job.status, JobStatus::AwaitingConfig))
    }

    /// Prefer the highlighted job only if it still needs confirmation.
    pub fn configure_next_job(&mut self) {
        let index = self
            .queue
            .jobs
            .get(self.queue_cursor)
            .filter(|job| matches!(job.status, JobStatus::AwaitingConfig))
            .map(|_| self.queue_cursor)
            .or_else(|| {
                self.queue
                    .jobs
                    .iter()
                    .position(|job| matches!(job.status, JobStatus::AwaitingConfig))
            });
        let Some(index) = index else {
            return;
        };
        self.navigate_to_track_config(index);
    }

    /// Whether the job at `index` can leave the queue: waiting or finished,
    /// with no analysis or disc run in flight, and not the job being encoded.
    pub fn can_remove_job(&self, index: usize) -> bool {
        let Some(job) = self.queue.jobs.get(index) else {
            return false;
        };
        let waiting_or_done = matches!(job.status, JobStatus::Ready | JobStatus::AwaitingConfig)
            || job.status.is_terminal();
        waiting_or_done
            && !self.analysis_active()
            && !self.disc_operation_active()
            && (!self.encoding_active || index != self.queue.current_job_index)
    }

    /// Remove the job at `index`, deleting a ripped title's staging files.
    pub fn remove_job(&self, index: usize) {
        if let Some(id) = self.daemon_id(index) {
            self.send_to_daemon(ClientRequest::Remove(id));
        }
    }

    /// Whether the job at `index` failed or was cancelled and can run again.
    pub fn can_retry(&self, index: usize) -> bool {
        self.queue
            .jobs
            .get(index)
            .is_some_and(EncodingJob::can_retry)
    }

    /// Whether several jobs can run again.
    pub fn can_retry_all(&self) -> bool {
        self.queue.jobs.iter().filter(|job| job.can_retry()).count() > 1
    }

    /// Queue the highlighted failed or cancelled job again, or `all` of them.
    pub fn retry_jobs(&mut self, all: bool) {
        let ids: Vec<u64> = if all {
            let jobs = self.session.ids.iter().zip(&self.queue.jobs);
            jobs.filter(|(_, job)| job.can_retry())
                .map(|(id, _)| *id)
                .collect()
        } else {
            if self.current_screen == Screen::Finish {
                self.queue_cursor = self.finish_cursor;
            }
            self.daemon_id(self.queue_cursor).into_iter().collect()
        };
        self.send_to_daemon(ClientRequest::Retry(ids));
    }

    /// Stop encoding the job with this daemon id; the others continue.
    pub fn skip_job(&self, id: u64) {
        self.send_to_daemon(ClientRequest::Skip(id));
    }

    /// The daemon id of the job being encoded.
    pub fn encoding_id(&self) -> Option<u64> {
        self.encoding_active
            .then(|| self.daemon_id(self.queue.current_job_index))
            .flatten()
    }

    /// Whether finished jobs can be cleared: nothing runs and one is listed.
    pub fn can_clear_finished(&self) -> bool {
        !self.work_active() && self.queue.jobs.iter().any(|job| job.status.is_terminal())
    }

    /// Whether clearing finished jobs would delete ripped titles.
    fn has_finished_rips(&self) -> bool {
        self.queue
            .jobs
            .iter()
            .any(|job| job.temporary && job.status.is_terminal())
    }

    pub fn clear_finished(&self) {
        let confirm = self.has_finished_rips();
        self.send_to_daemon(ClientRequest::ClearFinished(json!({"confirm": confirm})));
    }

    /// Clear finished jobs, asking first when ripped titles would be deleted.
    pub fn request_clear_finished(&mut self) {
        if self.has_finished_rips() {
            self.confirm_dialog = Some((ConfirmAction::ClearFinishedRips, false));
        } else {
            self.clear_finished();
        }
    }

    pub fn new_conversion(&mut self) {
        self.request_clear_finished();
        self.navigate_to_home();
    }
}

/// How many of `others` list other audio or subtitle languages than `open`,
/// or list them in another order.
pub fn differing_layouts(open: &EncodingJob, others: &[&EncodingJob]) -> usize {
    fn layout(job: &EncodingJob) -> Vec<(bool, Option<&str>)> {
        let known = |tag: &'_ str| crate::queue::job::language_canonical(tag);
        let audio = job.audio_tracks.iter().map(|track| (true, &track.language));
        let subtitles = job
            .subtitle_tracks
            .iter()
            .map(|track| (false, &track.language));
        audio
            .chain(subtitles)
            .map(|(is_audio, tag)| {
                (
                    is_audio,
                    tag.as_deref().map(|tag| known(tag).unwrap_or(tag)),
                )
            })
            .collect()
    }
    let expected = layout(open);
    others.iter().filter(|job| layout(job) != expected).count()
}

/// Dialog option index for a DV mode (0 = keep DV, 1 = HDR10)
fn dv_mode_index(mode: DvMode) -> usize {
    match mode {
        DvMode::KeepDolbyVision => 0,
        DvMode::ToHdr10 => 1,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crossterm::event::KeyCode;
    use std::sync::Arc;

    pub(crate) fn empty_app() -> App {
        let (session, _, _) = session();
        let first = snapshot_with(1, false, &[]);
        App::attached(AppConfig::default(), session, &first)
    }

    fn session() -> (
        RemoteSession,
        Receiver<crate::daemon::client::ClientRequest>,
        mpsc::Sender<crate::daemon::client::ClientEvent>,
    ) {
        let (requests, sent) = mpsc::channel();
        let (events_tx, events) = mpsc::channel();
        let session = RemoteSession {
            reachable: false,
            ..RemoteSession::new(requests, events)
        };
        (session, sent, events_tx)
    }

    fn daemon_snapshot(encoding: bool) -> (crate::daemon::client::RemoteSnapshot, Vec<u64>) {
        let mut state = crate::daemon::state::DaemonState::new(AppConfig::default());
        state.instance = 1;
        let mut active = EncodingJob::new(PathBuf::from("/nonexistent/a.mkv"));
        if encoding {
            active.status = JobStatus::Encoding { progress: 37.5 };
        }
        let ids = vec![
            state.queue.push(active),
            state
                .queue
                .push(EncodingJob::new(PathBuf::from("/nonexistent/b.mkv"))),
        ];
        state.encoding_active = encoding;
        let mut snapshot = crate::daemon::client::snapshot_of(state);
        snapshot.taken_ms = 777;
        (snapshot, ids)
    }

    #[test]
    fn attaching_to_an_encoding_daemon_opens_on_its_queue() {
        let (session, sent, _events) = session();
        let (first, ids) = daemon_snapshot(true);

        let app = App::attached(AppConfig::default(), session, &first);

        assert_eq!(app.current_screen, Screen::Queue);
        assert!(app.encoding_active);
        assert_eq!(app.queue.jobs.len(), 2);
        assert!(matches!(
            app.queue.jobs[0].status,
            JobStatus::Encoding { progress } if (progress - 37.5).abs() < f64::EPSILON
        ));
        assert_eq!(app.queue.jobs[1].path, PathBuf::from("/nonexistent/b.mkv"));
        let remote = &app.session;
        assert_eq!(remote.ids, ids);
        assert_eq!(remote.last_taken_ms, 777);
        assert!(remote.reachable);
        assert!(remote.was_encoding);
        assert!(!remote.host_settings_read_only);
        assert!(matches!(
            sent.try_recv(),
            Ok(crate::daemon::client::ClientRequest::SettingsAccess)
        ));
        assert!(sent.try_recv().is_err());
    }

    /// An attached app on the idle two-job snapshot; returns it with its request receiver and event sender.
    pub(crate) fn attached_app() -> (
        App,
        Receiver<crate::daemon::client::ClientRequest>,
        mpsc::Sender<crate::daemon::client::ClientEvent>,
    ) {
        let (session, sent, events) = session();
        let (first, _) = daemon_snapshot(false);
        let app = App::attached(AppConfig::default(), session, &first);
        while sent.try_recv().is_ok() {}
        (app, sent, events)
    }

    fn feed(
        app: &mut App,
        events: &mpsc::Sender<crate::daemon::client::ClientEvent>,
        snapshot: crate::daemon::client::RemoteSnapshot,
    ) {
        events
            .send(crate::daemon::client::ClientEvent::Snapshot(Box::new(
                snapshot,
            )))
            .unwrap();
        app.process_client_events();
    }

    pub(crate) fn snapshot_with(
        taken_ms: u64,
        encoding: bool,
        paths: &[&str],
    ) -> crate::daemon::client::RemoteSnapshot {
        let mut state = crate::daemon::state::DaemonState::new(AppConfig::default());
        state.instance = 1;
        for path in paths {
            state.queue.push(EncodingJob::new(PathBuf::from(path)));
        }
        state.encoding_active = encoding;
        let mut snapshot = crate::daemon::client::snapshot_of(state);
        snapshot.taken_ms = taken_ms;
        snapshot
    }

    fn sent_tracks(id: u64, apply_to_remaining: bool) -> SentTracks {
        SentTracks {
            id,
            choices: TrackChoices::of(&EncodingJob::new(PathBuf::from("a.mkv"))),
            replaces: apply_to_remaining.then(Vec::new),
        }
    }

    fn remote(app: &App) -> &RemoteSession {
        &app.session
    }

    #[test]
    fn a_snapshot_replaces_the_queue_and_ids() {
        let (mut app, _sent, events) = attached_app();
        let mut snapshot = snapshot_with(900, false, &["/nonexistent/x.mkv"]);
        snapshot.queue.ids = vec![41];

        feed(&mut app, &events, snapshot);

        assert_eq!(app.queue.jobs.len(), 1);
        assert_eq!(app.queue.jobs[0].path, PathBuf::from("/nonexistent/x.mkv"));
        assert_eq!(remote(&app).ids, vec![41]);
        assert_eq!(remote(&app).last_taken_ms, 900);
    }

    #[test]
    fn an_unreadable_queue_reaches_the_tui_once_per_instance() {
        let base = std::env::temp_dir().join(format!("av1c_unreadable_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let queue_file = base.join("queue.json");
        std::fs::write(&queue_file, b"{not json").unwrap();
        let (_queue, kept) = crate::queue::state::load(&queue_file);
        let kept = kept.expect("the file is kept");
        let expected = {
            t(AppConfig::default().language, Msg::QueueUnreadable)
                .replace("{path}", &kept.display().to_string())
        };
        let snapshot = |instance: u64, taken_ms: u64| {
            let mut state = crate::daemon::state::DaemonState::new(AppConfig::default());
            state.instance = instance;
            state.unreadable_queue = Some(kept.clone());
            let mut snapshot = crate::daemon::client::snapshot_of(state);
            snapshot.taken_ms = taken_ms;
            snapshot
        };

        let (session, _sent, events) = session();
        let mut app = App::attached(AppConfig::default(), session, &snapshot(1, 100));
        assert_eq!(app.message.as_deref(), Some(expected.as_str()));

        app.clear_message();
        feed(&mut app, &events, snapshot(1, 200));
        assert_eq!(app.message, None);

        feed(&mut app, &events, snapshot(2, 300));
        assert_eq!(app.message.as_deref(), Some(expected.as_str()));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn an_older_snapshot_is_ignored() {
        let (mut app, _sent, events) = attached_app();
        feed(
            &mut app,
            &events,
            snapshot_with(1200, false, &["/n/new.mkv"]),
        );
        feed(
            &mut app,
            &events,
            snapshot_with(1100, false, &["/n/old.mkv", "/n/old2.mkv"]),
        );

        assert_eq!(app.queue.jobs.len(), 1);
        assert_eq!(app.queue.jobs[0].path, PathBuf::from("/n/new.mkv"));
        assert_eq!(remote(&app).last_taken_ms, 1200);
    }

    #[test]
    fn a_snapshot_keeps_the_track_config_being_edited() {
        let (mut app, _sent, events) = attached_app();
        let paths = ["/nonexistent/a.mkv", "/nonexistent/b.mkv"];
        app.queue.config_job_index = 1;
        app.current_screen = Screen::TrackConfig;
        app.queue.jobs[1].track_selection.audio_indices = vec![3];
        // The daemon moved the edited job to the front.
        let mut snapshot = snapshot_with(900, false, &[paths[1], paths[0]]);
        snapshot.queue.ids.reverse();

        feed(&mut app, &events, snapshot);

        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 0);
        assert_eq!(app.queue.jobs[0].path, PathBuf::from(paths[1]));
        assert_eq!(app.queue.jobs[0].track_selection.audio_indices, vec![3]);
        assert_eq!(
            app.queue.jobs[1].track_selection.audio_indices,
            Vec::<usize>::new()
        );
    }

    #[test]
    fn a_removed_job_under_track_config_returns_to_the_queue_with_an_error() {
        let (mut app, _sent, events) = attached_app();
        app.queue.config_job_index = 1;
        app.current_screen = Screen::TrackConfig;
        app.queue_cursor = 2;
        let mut snapshot = snapshot_with(900, false, &["/n/x.mkv", "/n/y.mkv", "/n/z.mkv"]);
        snapshot.queue.ids = vec![101, 102, 103];

        feed(&mut app, &events, snapshot);

        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(app.queue_cursor, 2);
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::JobRemovedByDaemon))
        );
        assert_eq!(app.message_kind, MessageKind::Error);
    }

    #[test]
    fn a_request_failure_without_an_http_answer_shows_a_translated_message() {
        let (mut app, _sent, events) = attached_app();
        reply(
            &mut app,
            &events,
            RequestKind::Cancel,
            Err(ClientError::Unreachable("connection refused".into())),
        );
        assert_eq!(
            app.message.as_deref(),
            Some("The daemon did not answer: connection refused")
        );

        app.config.language = crate::config::Language::Italian;
        reply(
            &mut app,
            &events,
            RequestKind::Cancel,
            Err(ClientError::BadResponse("incomplete response".into())),
        );
        assert_eq!(
            app.message.as_deref(),
            Some("Il daemon non ha risposto: incomplete response")
        );
        assert_eq!(app.message_kind, MessageKind::Error);
    }

    #[test]
    fn a_daemon_restart_closes_the_dialogs_that_name_queue_jobs() {
        for action in [
            ConfirmAction::RemoveRip(0),
            ConfirmAction::ClearFinishedRips,
            ConfirmAction::CancelEncoding,
            ConfirmAction::CancelAnalysis,
            ConfirmAction::CancelDisc,
        ] {
            let (mut app, _sent, events) = attached_app();
            app.confirm_dialog = Some((action, true));
            let mut restarted = snapshot_with(5, false, &["/nonexistent/a.mkv"]);
            restarted.instance = remote(&app).instance + 1;

            feed(&mut app, &events, restarted);

            assert_eq!(app.confirm_dialog, None, "{action:?}");
        }
    }

    #[test]
    fn a_daemon_restart_keeps_dialogs_unrelated_to_queue_jobs() {
        let (mut app, _sent, events) = attached_app();
        app.confirm_dialog = Some((ConfirmAction::ExitApp, true));
        let mut restarted = snapshot_with(5, false, &["/nonexistent/a.mkv"]);
        restarted.instance = remote(&app).instance + 1;

        feed(&mut app, &events, restarted);

        assert_eq!(app.confirm_dialog, Some((ConfirmAction::ExitApp, true)));
    }

    #[test]
    fn a_daemon_restart_under_track_config_drops_the_edit_and_returns_to_the_queue() {
        let (mut app, _sent, events) = attached_app();
        app.queue.config_job_index = 0;
        app.queue.jobs[0].track_selection.audio_indices = vec![3];
        app.current_screen = Screen::TrackConfig;
        let mut restarted = snapshot_with(5, false, &["/nonexistent/a.mkv"]);
        restarted.instance = remote(&app).instance + 1;

        feed(&mut app, &events, restarted);

        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(
            app.queue.jobs[0].track_selection.audio_indices,
            Vec::<usize>::new()
        );
        assert_eq!(
            app.message.as_deref(),
            Some("The daemon restarted; the track selection was discarded.")
        );
        assert_eq!(app.message_kind, MessageKind::Error);
    }

    #[test]
    fn a_daemon_restart_forgets_the_track_selection_in_flight() {
        let (mut app, _sent, events) = attached_app();
        app.session.tracks_in_flight = Some(sent_tracks(1, true));
        feed(
            &mut app,
            &events,
            snapshot_with(900, false, &["/nonexistent/a.mkv"]),
        );
        assert!(remote(&app).tracks_in_flight.is_some());

        let mut restarted = snapshot_with(5, false, &["/nonexistent/a.mkv"]);
        restarted.instance = remote(&app).instance + 1;
        feed(&mut app, &events, restarted);

        assert!(remote(&app).tracks_in_flight.is_none());
    }

    #[test]
    fn a_snapshot_of_the_same_daemon_run_keeps_track_config_open() {
        let (mut app, _sent, events) = attached_app();
        app.queue.config_job_index = 0;
        app.queue.jobs[0].track_selection.audio_indices = vec![3];
        app.current_screen = Screen::TrackConfig;

        feed(
            &mut app,
            &events,
            snapshot_with(900, false, &["/nonexistent/a.mkv"]),
        );

        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.jobs[0].track_selection.audio_indices, vec![3]);
    }

    #[test]
    fn an_encode_ending_while_attached_opens_finish() {
        let (mut app, _sent, events) = attached_app();
        feed(&mut app, &events, snapshot_with(900, true, &["/n/a.mkv"]));
        app.navigate_to_queue();
        let mut done = snapshot_with(901, false, &["/n/a.mkv"]);
        done.queue.state.jobs[0].status = JobStatus::Done;
        done.queue.state.jobs[0].output_path = Some("/nonexistent/out.mkv".into());
        done.queue.state.jobs[0].output_size = Some(42);
        feed(&mut app, &events, done);

        assert_eq!(app.current_screen, Screen::Finish);
        assert_eq!(app.queue.jobs[0].output_size, Some(42));
        assert!(!remote(&app).was_encoding);
    }

    #[test]
    fn attaching_after_the_encode_ended_does_not_open_finish() {
        let (mut app, _sent, events) = attached_app();
        let mut done = snapshot_with(900, false, &["/n/a.mkv"]);
        done.queue.state.jobs[0].status = JobStatus::Done;

        feed(&mut app, &events, done);

        assert_eq!(app.current_screen, Screen::Home);
    }

    #[test]
    fn a_snapshot_maps_the_daemon_disc_state() {
        let (mut app, _sent, events) = attached_app();
        let cases = [
            (
                Some("no disc"),
                true,
                true,
                true,
                DiscState::Failed("no disc".into()),
            ),
            (None, true, true, true, DiscState::Scanning),
            (None, false, true, true, DiscState::Ready),
            (None, false, false, true, DiscState::Discovering),
            (None, false, false, false, DiscState::Ready),
        ];
        for (taken, (error, scanning, active, listing, expected)) in (1000..).zip(cases) {
            let mut snapshot = snapshot_with(taken, false, &[]);
            snapshot.disc.error = error.map(str::to_string);
            snapshot.disc.scanning = scanning;
            snapshot.disc.active = active;
            snapshot.disc.listing = listing;
            snapshot.disc.titles = vec![DiscTitle {
                id: 7,
                name: "Main".into(),
                duration: std::time::Duration::ZERO,
                size_bytes: 0,
                chapters: 0,
                tracks: Vec::new(),
            }];
            feed(&mut app, &events, snapshot);
            assert_eq!(app.disc_state, expected);
            assert_eq!(app.disc_titles.len(), 1);
            assert_eq!(app.disc_titles[0].id, 7);
        }
    }

    #[test]
    fn a_shrinking_queue_clamps_the_cursors() {
        let (mut app, _sent, events) = attached_app();
        app.queue_cursor = 1;
        app.finish_cursor = 1;

        feed(&mut app, &events, snapshot_with(900, false, &["/n/a.mkv"]));

        assert_eq!(app.queue_cursor, 0);
        assert_eq!(app.finish_cursor, 0);
    }

    #[test]
    fn unreachable_and_reachable_toggle_the_retry_message() {
        let (mut app, _sent, events) = attached_app();
        events
            .send(crate::daemon::client::ClientEvent::Unreachable(
                "refused".into(),
            ))
            .unwrap();
        app.process_client_events();

        assert!(!remote(&app).reachable);
        let retrying = t(app.config.language, Msg::DaemonUnreachableRetrying);
        assert_eq!(app.message.as_deref(), Some(retrying));

        events
            .send(crate::daemon::client::ClientEvent::Reachable)
            .unwrap();
        app.process_client_events();

        assert!(remote(&app).reachable);
        assert!(app.message.is_none());
    }

    #[test]
    fn an_http_error_reply_is_shown() {
        let (mut app, _sent, events) = attached_app();
        events
            .send(crate::daemon::client::ClientEvent::Reply {
                request: crate::daemon::client::RequestKind::Remove,
                result: Err(crate::daemon::client::ClientError::Http {
                    status: 409,
                    error: "job is encoding".into(),
                }),
            })
            .unwrap();

        app.process_client_events();

        assert_eq!(app.message.as_deref(), Some("job is encoding"));
        assert_eq!(app.message_kind, MessageKind::Error);
    }

    #[test]
    fn dropping_the_client_keeps_the_daemon_rips() {
        let root = std::env::temp_dir().join(format!("av1c-attached-rips-{}", std::process::id()));
        let file = crate::disc::staging::staged_rip(&root, u32::MAX);
        let (mut app, _sent, _events) = attached_app();
        app.config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
        app.queue.jobs[0].path.clone_from(&file);
        app.queue.jobs[0].temporary = true;

        drop(app);

        assert!(file.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    use crate::daemon::client::{ClientError, ClientEvent, ClientRequest, RequestKind};
    use serde_json::json;

    fn reply(
        app: &mut App,
        events: &mpsc::Sender<ClientEvent>,
        request: RequestKind,
        result: Result<serde_json::Value, ClientError>,
    ) {
        events.send(ClientEvent::Reply { request, result }).unwrap();
        app.process_client_events();
    }

    fn http_error(error: &str) -> Result<serde_json::Value, ClientError> {
        Err(ClientError::Http {
            status: 409,
            error: error.into(),
        })
    }

    /// An attached app showing two daemon jobs with the ids `[7, 9]`.
    fn attached_with_ids() -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        let mut snapshot = snapshot_with(900, false, &["/n/a.mkv", "/n/b.mkv"]);
        snapshot.queue.ids = vec![7, 9];
        feed(&mut app, &events, snapshot);
        (app, sent, events)
    }

    fn sent_requests(sent: &Receiver<ClientRequest>) -> Vec<ClientRequest> {
        sent.try_iter().collect()
    }

    #[test]
    fn remove_sends_the_id_shown_at_the_cursor() {
        let (mut app, sent, events) = attached_with_ids();
        app.queue_cursor = 1;

        app.remove_job(app.queue_cursor);
        assert_eq!(sent_requests(&sent), vec![ClientRequest::Remove(9)]);
        assert_eq!(app.queue.jobs.len(), 2);

        let mut snapshot = snapshot_with(901, false, &["/n/b.mkv"]);
        snapshot.queue.ids = vec![9];
        feed(&mut app, &events, snapshot);
        app.remove_job(app.queue_cursor);

        assert_eq!(app.queue_cursor, 0);
        assert_eq!(sent_requests(&sent), vec![ClientRequest::Remove(9)]);
    }

    #[test]
    fn finished_and_cancelled_jobs_above_the_encode_can_be_removed() {
        let mut app = empty_app();
        app.queue.jobs = [
            JobStatus::Done,
            JobStatus::Skipped {
                reason: "cancelled".into(),
            },
            JobStatus::Encoding { progress: 10.0 },
            JobStatus::Ready,
        ]
        .into_iter()
        .map(|status| {
            let mut job = EncodingJob::new(PathBuf::from("a.mkv"));
            job.status = status;
            job
        })
        .collect();
        app.encoding_active = true;
        app.queue.current_job_index = 2;

        let removable: Vec<bool> = (0..4).map(|index| app.can_remove_job(index)).collect();
        assert_eq!(removable, [true, true, false, true]);

        // The daemon still holds a job that has just finished.
        app.queue.jobs[2].status = JobStatus::Done;
        assert!(!app.can_remove_job(2));
    }

    #[test]
    fn the_queue_cursor_follows_its_job_across_snapshots() {
        let (mut app, sent, events) = attached_with_ids();
        app.queue_cursor = 1;

        app.queue_move_selected_up();
        assert_eq!(sent_requests(&sent), vec![ClientRequest::MoveUp(9)]);
        assert_eq!(app.queue_cursor, 1);

        let mut snapshot = snapshot_with(901, false, &["/n/b.mkv", "/n/a.mkv"]);
        snapshot.queue.ids = vec![9, 7];
        feed(&mut app, &events, snapshot);

        assert_eq!(app.queue_cursor, 0);
        assert_eq!(app.queue.jobs[0].path, PathBuf::from("/n/b.mkv"));
    }

    #[test]
    fn a_rip_removal_awaiting_confirmation_follows_its_job() {
        let (mut app, sent, events) = attached_with_ids();
        app.confirm_dialog = Some((ConfirmAction::RemoveRip(1), false));

        let mut reordered = snapshot_with(901, false, &["/n/b.mkv", "/n/a.mkv"]);
        reordered.queue.ids = vec![9, 7];
        feed(&mut app, &events, reordered);
        assert_eq!(
            app.confirm_dialog,
            Some((ConfirmAction::RemoveRip(0), false))
        );

        let mut gone = snapshot_with(902, false, &["/n/a.mkv"]);
        gone.queue.ids = vec![7];
        feed(&mut app, &events, gone);
        assert_eq!(app.confirm_dialog, None);
        assert_eq!(sent_requests(&sent), vec![]);
    }

    #[test]
    fn queue_actions_while_attached_go_to_the_daemon() {
        let (mut app, sent, _events) = attached_with_ids();
        app.encoding_active = true;
        app.queue.jobs[1].status = JobStatus::Ready;

        app.cancel_encoding();
        app.cancel_analysis();

        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::Cancel, ClientRequest::CancelAnalysis]
        );
        assert!(matches!(app.queue.jobs[1].status, JobStatus::Ready));
    }

    #[test]
    fn clearing_finished_while_attached_confirms_only_shown_rips() {
        let (mut app, sent, events) = attached_with_ids();
        app.queue.jobs[0].status = JobStatus::Done;

        app.clear_finished();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::ClearFinished(json!({"confirm": false}))]
        );
        assert_eq!(app.queue.jobs.len(), 2);

        app.queue.jobs[0].temporary = true;
        app.clear_finished();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::ClearFinished(json!({"confirm": true}))]
        );

        reply(
            &mut app,
            &events,
            RequestKind::ClearFinished,
            Ok(json!({"removed": 1})),
        );
        assert_eq!(
            app.message.as_deref(),
            Some(
                t(app.config.language, Msg::RemovedFinished)
                    .replace("{n}", "1")
                    .as_str()
            )
        );
    }

    #[test]
    fn analysis_and_disc_runs_in_the_daemon_count_as_work() {
        let (mut app, _sent, events) = attached_with_ids();
        let mut idle = snapshot_with(901, false, &["/n/a.mkv", "/n/b.mkv"]);
        for job in &mut idle.queue.state.jobs {
            job.status = JobStatus::Ready;
        }
        feed(&mut app, &events, idle);
        assert!(!app.analysis_active());
        assert!(!app.disc_operation_active());
        assert!(!app.work_active());

        let mut snapshot = snapshot_with(902, false, &["/n/a.mkv", "/n/b.mkv"]);
        snapshot.queue.state.jobs[0].status = JobStatus::Ready;
        snapshot.queue.state.jobs[1].status = JobStatus::Analyzing;
        snapshot.disc.active = true;
        feed(&mut app, &events, snapshot);

        assert!(app.analysis_active());
        assert!(app.disc_operation_active());
        assert!(app.work_active());
    }

    #[test]
    fn browsing_while_attached_lists_the_daemon_directory() {
        let (mut app, sent, events) = attached_app();
        app.current_dir = PathBuf::from("/srv/media");
        app.selection_mode = SelectionMode::File;

        app.refresh_dir_entries();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::Browse {
                path: "/srv/media".into(),
                show_hidden: false,
            }]
        );

        reply(
            &mut app,
            &events,
            RequestKind::Browse,
            Ok(json!({
                "path": "/srv/media",
                "parent": "/srv",
                "dirs": [{"name": "Shows", "symlink": false}],
                "files": [
                    {"name": "a.mkv", "size": 12, "is_video": true, "is_iso": false},
                    {"name": "disc.iso", "size": 5, "is_video": false, "is_iso": true},
                    {"name": "notes.txt", "size": 1, "is_video": false, "is_iso": false},
                ],
            })),
        );

        assert_eq!(app.current_dir, PathBuf::from("/srv/media"));
        assert_eq!(
            app.dir_entries,
            vec![
                Entry::parent(),
                Entry {
                    path: PathBuf::from("/srv/media/Shows"),
                    is_dir: true,
                    size: None,
                },
                Entry {
                    path: PathBuf::from("/srv/media/a.mkv"),
                    is_dir: false,
                    size: Some(12),
                },
            ]
        );
    }

    #[test]
    fn a_refused_browse_falls_back_to_the_daemon_start_folder() {
        let (mut app, sent, events) = attached_app();
        app.current_dir = PathBuf::from("/outside");
        app.refresh_dir_entries();
        let _ = sent_requests(&sent);

        reply(
            &mut app,
            &events,
            RequestKind::Browse,
            http_error("outside the browse root"),
        );
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::Browse {
                path: String::new(),
                show_hidden: false,
            }]
        );

        reply(&mut app, &events, RequestKind::Browse, http_error("no"));
        assert_eq!(sent_requests(&sent), vec![]);
    }

    /// The folders asked for since the last call, and whether with hidden entries.
    fn browsed(sent: &Receiver<ClientRequest>) -> Vec<(String, bool)> {
        sent_requests(sent)
            .into_iter()
            .filter_map(|request| match request {
                ClientRequest::Browse { path, show_hidden } => Some((path, show_hidden)),
                _ => None,
            })
            .collect()
    }

    /// Answers a browse request with the folder `path` holding `dirs`.
    fn list_folder(app: &mut App, events: &mpsc::Sender<ClientEvent>, path: &str, dirs: &[&str]) {
        let dirs: Vec<_> = dirs.iter().map(|name| json!({"name": name})).collect();
        let listing = json!({"path": path, "parent": "/", "dirs": dirs, "files": []});
        reply(app, events, RequestKind::Browse, Ok(listing));
    }

    /// The file explorer open on `path` with `dirs` below `..`.
    fn exploring(
        path: &str,
        dirs: &[&str],
    ) -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        app.navigate_to_explorer(false, false);
        list_folder(&mut app, &events, path, dirs);
        let _ = sent_requests(&sent);
        (app, sent, events)
    }

    fn highlighted(app: &App) -> String {
        assert_eq!(app.explorer_list_state.selected(), Some(app.explorer_index));
        app.dir_entries[app.explorer_index].name()
    }

    #[test]
    fn going_up_highlights_the_folder_you_left() {
        let (mut app, sent, events) = exploring("/m/Films", &["a"]);
        app.enter_directory();
        assert_eq!(browsed(&sent), [("/m".to_string(), false)]);
        list_folder(&mut app, &events, "/m", &["Books", "Films", "Shows"]);
        assert_eq!(highlighted(&app), "Films");

        // Opening a subfolder starts at the top.
        app.enter_directory();
        let films = Path::new("/m").join("Films").display().to_string();
        assert_eq!(browsed(&sent), [(films, false)]);
        list_folder(&mut app, &events, "/m/Films", &["Films", "Films2"]);
        assert_eq!(app.explorer_index, 0);

        // So does a parent that no longer lists the folder.
        app.enter_directory();
        list_folder(&mut app, &events, "/m", &["Books", "Shows"]);
        assert_eq!(app.explorer_index, 0);
    }

    #[test]
    fn a_refused_folder_keeps_the_listing_and_the_cursor() {
        let (mut app, sent, events) = exploring("/m", &["Films", "private"]);
        let rows = app.dir_entries.clone();
        for row in [0, 2] {
            app.explorer_index = row;
            app.explorer_list_state.select(Some(row));
            app.enter_directory();
            app.enter_directory();
            app.toggle_hidden();
            assert_eq!(browsed(&sent).len(), 1, "one folder at a time");
            assert_eq!(app.current_dir, PathBuf::from("/m"), "until it is listed");
            reply(
                &mut app,
                &events,
                RequestKind::Browse,
                http_error("refused"),
            );

            assert_eq!(browsed(&sent), []);
            assert_eq!(app.current_dir, PathBuf::from("/m"));
            assert_eq!(app.dir_entries, rows);
            assert_eq!(app.explorer_index, row);
            assert_eq!(app.explorer_return, None);
            assert_eq!(app.message.as_deref(), Some("refused"));
        }
    }

    #[test]
    fn hidden_folders_are_listed_only_on_request() {
        let press =
            |app: &mut App, key| crate::handle_key(app, crossterm::event::KeyCode::Char(key));
        let (mut app, sent, events) = exploring("/m", &["Films", "Shows"]);
        app.explorer_move_down();
        app.explorer_move_down();
        press(&mut app, '.');
        assert_eq!(browsed(&sent), [("/m".to_string(), true)]);
        list_folder(&mut app, &events, "/m", &[".cache", "Films", "Shows"]);
        assert_eq!(highlighted(&app), "Shows");

        press(&mut app, '.');
        assert_eq!(browsed(&sent), [("/m".to_string(), false)]);
        list_folder(&mut app, &events, "/m", &["Films", "Shows"]);
        assert_eq!(highlighted(&app), "Shows");
    }

    /// Types each character, then checks the highlighted name.
    fn type_and_expect(app: &mut App, steps: &[(char, &str)]) {
        for &(c, name) in steps {
            crate::handle_key(app, crossterm::event::KeyCode::Char(c));
            assert_eq!(highlighted(app), name, "after {c:?}");
        }
    }

    #[test]
    fn search_moves_to_matching_names() {
        let names = ["Alien", "Beta", "ÈVE", "alphabet", "Zeta"];
        let (mut app, _sent, _events) = exploring("/m", &names);
        // The search starts below "Alien", so "al" finds the later match first.
        app.explorer_move_down();
        app.explorer_move_down();
        type_and_expect(&mut app, &[('/', "Beta"), ('A', "Beta"), ('L', "alphabet")]);
        for name in ["Alien", "alphabet"] {
            crate::handle_key(&mut app, KeyCode::Down);
            assert_eq!(highlighted(&app), name);
        }
        for name in ["Alien", "alphabet"] {
            crate::handle_key(&mut app, KeyCode::Up);
            assert_eq!(highlighted(&app), name);
        }
        // Without a match the cursor stays.
        type_and_expect(&mut app, &[('x', "alphabet")]);
        crate::handle_key(&mut app, KeyCode::Down);
        assert_eq!(highlighted(&app), "alphabet");
        for _ in 0..3 {
            crate::handle_key(&mut app, KeyCode::Backspace);
        }
        assert_eq!(highlighted(&app), "Beta");
        type_and_expect(&mut app, &[('è', "ÈVE")]);
        // ".." never matches.
        crate::handle_key(&mut app, KeyCode::Backspace);
        type_and_expect(&mut app, &[('.', "Beta")]);
    }

    #[test]
    fn ending_a_search_keeps_or_restores_the_row() {
        for (key, name) in [(KeyCode::Enter, "Zeta"), (KeyCode::Esc, "Alien")] {
            let (mut app, sent, _events) = exploring("/m", &["Alien", "Zeta"]);
            app.explorer_move_down();
            type_and_expect(&mut app, &[('/', "Alien"), ('z', "Zeta")]);
            crate::handle_key(&mut app, key);
            assert_eq!(app.explorer_search, None);
            assert_eq!(highlighted(&app), name);
            assert_eq!(app.current_screen, Screen::FileExplorer);
            assert_eq!(browsed(&sent), [], "Enter must not open the folder");
        }
    }

    #[test]
    fn shortcut_letters_are_text_while_searching() {
        for reachable in [true, false] {
            let (mut app, sent, _events) = exploring("/m", &["Alien"]);
            app.session.reachable = reachable;
            for c in "/qjk? ./".chars() {
                crate::handle_key(&mut app, crossterm::event::KeyCode::Char(c));
            }
            assert_eq!(app.explorer_search, Some(("qjk? ./".into(), 0)));
            assert!(app.is_typing());
            assert!(!app.should_quit && !app.help_open && !app.show_hidden);
            assert_eq!(sent_requests(&sent), []);
        }
    }

    #[test]
    fn a_new_listing_keeps_the_text_being_typed() {
        let (mut app, sent, events) = exploring("/m", &["Alien", "Zeta"]);
        app.explorer_move_down();
        app.enter_directory();
        assert_eq!(browsed(&sent).len(), 1);
        type_and_expect(&mut app, &[('/', "Alien"), ('e', "Alien")]);
        list_folder(&mut app, &events, "/m/Alien", &["Beta", "Eq", "Sequel"]);
        assert_eq!(highlighted(&app), "Beta");
        type_and_expect(&mut app, &[('q', "Eq"), ('u', "Sequel")]);
        assert!(!app.should_quit);
        // Esc returns to where the new listing started.
        crate::handle_key(&mut app, crossterm::event::KeyCode::Esc);
        assert_eq!(app.explorer_index, 0);

        // A search does not survive leaving the explorer.
        crate::handle_key(&mut app, crossterm::event::KeyCode::Char('/'));
        assert!(app.is_typing());
        app.navigate_to_home();
        assert!(!app.is_typing());
        app.navigate_to_explorer(false, false);
        assert_eq!(app.explorer_search, None);
    }

    #[test]
    fn only_the_last_of_several_folder_requests_counts() {
        // A folder refused after the browser was closed and opened again.
        let (mut app, sent, events) = exploring("/m", &["private"]);
        app.explorer_move_down();
        app.enter_directory();
        app.navigate_to_home();
        app.navigate_to_explorer(false, false);
        assert_eq!(browsed(&sent).len(), 2);
        reply(
            &mut app,
            &events,
            RequestKind::Browse,
            http_error("refused"),
        );
        assert_eq!(browsed(&sent), []);
        assert_eq!(app.current_dir, PathBuf::from("/m"));
        list_folder(&mut app, &events, "/m", &["Films"]);
        assert_eq!(app.dir_entries.len(), 2);

        // Nothing else is asked for until the reload is answered, whatever it says.
        app.explorer_index = 1;
        app.toggle_hidden();
        app.toggle_hidden();
        app.enter_directory();
        assert_eq!(browsed(&sent), [("/m".to_string(), true)]);
        reply(&mut app, &events, RequestKind::Browse, Ok(json!({})));
        app.enter_directory();
        let films = Path::new("/m").join("Films").display().to_string();
        assert_eq!(browsed(&sent), [(films, true)]);
    }

    fn reviewed(app: &App) -> Vec<String> {
        let shown = app.queue.jobs[app.batch_start..].iter();
        let shown: Vec<_> = shown.map(EncodingJob::filename).collect();
        let pending: Vec<_> = remote(app)
            .pending
            .iter()
            .map(EncodingJob::filename)
            .collect();
        assert_eq!(shown, pending);
        shown
    }

    #[test]
    fn a_file_can_be_removed_during_review() {
        let (mut app, sent, events) = attached_app();
        app.selection_mode = SelectionMode::File;
        let paths = ["/m/a.mkv", "/m/b.mkv", "/m/c.mkv", "/m/d.mkv"];
        assert!(app.append_jobs(paths.map(PathBuf::from).to_vec()));
        app.navigate_to_file_confirm();
        let queued = app.batch_start;

        app.file_confirm_scroll = 1;
        crate::handle_key(&mut app, KeyCode::Char('x'));
        assert_eq!(reviewed(&app), ["a.mkv", "c.mkv", "d.mkv"]);
        assert_eq!(app.file_confirm_scroll, 1);

        app.file_confirm_scroll = 2;
        crate::handle_key(&mut app, KeyCode::Delete);
        assert_eq!(reviewed(&app), ["a.mkv", "c.mkv"]);
        assert_eq!(app.file_confirm_scroll, 1);

        // A shorter daemon queue moves the batch but not its files.
        feed(
            &mut app,
            &events,
            snapshot_with(u64::MAX, false, &["/n/a.mkv"]),
        );
        assert_eq!((queued, app.batch_start), (2, 1));
        assert_eq!(reviewed(&app), ["a.mkv", "c.mkv"]);
        crate::handle_key(&mut app, KeyCode::Char('x'));
        assert_eq!(reviewed(&app), ["a.mkv"]);
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(sent_requests(&sent), []);

        // Going back keeps the marks of the files that are left.
        crate::handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.selected_files, [PathBuf::from("/m/a.mkv")]);
    }

    #[test]
    fn a_trimmed_folder_is_reviewed_and_added_file_by_file() {
        for trimmed in [true, false] {
            let (mut app, sent, events) = attached_app();
            app.navigate_to_explorer(true, true);
            app.scan_folder(Path::new("/m"), true);
            let files = json!({"files": ["/m/a.mkv", "/m/b.mkv", "/m/c.mkv"]});
            reply(&mut app, &events, RequestKind::AddPreview, Ok(files));
            assert_eq!(app.current_screen, Screen::FileConfirm);
            let _ = sent_requests(&sent);

            if trimmed {
                crate::handle_key(&mut app, KeyCode::Char('x'));
            }
            crate::handle_key(&mut app, KeyCode::Enter);

            let expected = if trimmed {
                ClientRequest::Add {
                    paths: vec!["/m/b.mkv".into(), "/m/c.mkv".into()],
                }
            } else {
                ClientRequest::AddFolder {
                    path: "/m".into(),
                    mode: "folder_recursive",
                }
            };
            assert_eq!(sent_requests(&sent), [expected]);
        }
    }

    #[test]
    fn removing_the_last_reviewed_file_returns_to_the_browser() {
        let (mut app, sent, _events) = picked_files();
        for _ in 0..2 {
            crate::handle_key(&mut app, crossterm::event::KeyCode::Char('x'));
        }
        assert_eq!(app.current_screen, Screen::FileExplorer);
        assert_eq!(app.selected_files, Vec::<PathBuf>::new());
        assert!(!app.unconfirmed_choices());
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(sent_requests(&sent), []);
    }

    #[test]
    fn a_folder_pick_previews_and_fills_file_confirm() {
        let (mut app, sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::Folder;

        app.scan_folder(Path::new("/srv/media"), false);
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::AddPreview {
                path: "/srv/media".into(),
                mode: "folder",
            }]
        );

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/srv/media/a.mkv", "/srv/media/b.mkv"]})),
        );

        assert_eq!(app.current_screen, Screen::FileConfirm);
        assert_eq!(app.batch_start, 2);
        let batch: Vec<PathBuf> = app.queue.jobs[app.batch_start..]
            .iter()
            .map(|job| job.path.clone())
            .collect();
        assert_eq!(
            batch,
            vec![
                PathBuf::from("/srv/media/a.mkv"),
                PathBuf::from("/srv/media/b.mkv")
            ]
        );
        assert_eq!(remote(&app).pending.len(), 2);
        assert_eq!(sent_requests(&sent), vec![]);
    }

    /// An attached app on File Confirm with the folder batch `/srv/media/{a,b}.mkv`.
    fn previewed_folder() -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::Folder;
        app.scan_folder(Path::new("/srv/media"), false);
        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/srv/media/a.mkv", "/srv/media/b.mkv"]})),
        );
        let _ = sent_requests(&sent);
        (app, sent, events)
    }

    #[test]
    fn a_cancelled_preview_reply_is_never_shown_as_the_next_folders_files() {
        let (mut app, sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::Folder;
        app.scan_folder(Path::new("/A"), false);
        app.cancel_folder_scan();
        app.scan_folder(Path::new("/B"), false);
        assert_eq!(
            sent_requests(&sent),
            vec![
                ClientRequest::AddPreview {
                    path: "/A".into(),
                    mode: "folder"
                },
                ClientRequest::AddPreview {
                    path: "/B".into(),
                    mode: "folder"
                }
            ]
        );

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/A/a1.mkv", "/A/a2.mkv"]})),
        );
        assert_eq!(app.current_screen, Screen::FileExplorer);
        assert!(remote(&app).pending.is_empty());
        assert!(app.queue.jobs.iter().all(|job| !job.path.starts_with("/A")));

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/B/b1.mkv", "/B/b2.mkv"]})),
        );
        assert_eq!(app.current_screen, Screen::FileConfirm);
        let batch: Vec<PathBuf> = app.queue.jobs[app.batch_start..]
            .iter()
            .map(|job| job.path.clone())
            .collect();
        assert_eq!(
            batch,
            vec![PathBuf::from("/B/b1.mkv"), PathBuf::from("/B/b2.mkv")]
        );

        app.confirm_queued_files();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::AddFolder {
                path: "/B".into(),
                mode: "folder",
            }]
        );
    }

    #[test]
    fn a_snapshot_keeps_the_pending_file_batch() {
        let (mut app, _sent, events) = previewed_folder();

        feed(
            &mut app,
            &events,
            snapshot_with(900, false, &["/n/only.mkv"]),
        );

        assert_eq!(app.current_screen, Screen::FileConfirm);
        assert_eq!(app.batch_start, 1);
        let batch: Vec<PathBuf> = app.queue.jobs[app.batch_start..]
            .iter()
            .map(|job| job.path.clone())
            .collect();
        assert_eq!(
            batch,
            vec![
                PathBuf::from("/srv/media/a.mkv"),
                PathBuf::from("/srv/media/b.mkv")
            ]
        );
    }

    #[test]
    fn confirming_a_folder_batch_adds_the_folder() {
        let (mut app, sent, _events) = previewed_folder();

        app.confirm_queued_files();

        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::AddFolder {
                path: "/srv/media".into(),
                mode: "folder",
            }]
        );
        assert_eq!(remote(&app).pending.len(), 0);
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.current_screen, Screen::Queue);
    }

    /// An attached app on File Confirm with the file batch `/m/a.mkv`, `/m/b.mkv`.
    fn picked_files() -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::File;
        app.dir_entries = vec![Entry {
            path: PathBuf::from("/m/b.mkv"),
            is_dir: false,
            size: None,
        }];
        app.explorer_index = 0;
        app.selected_files = vec![PathBuf::from("/m/a.mkv"), PathBuf::from("/m/b.mkv")];
        app.select_explorer_entry();
        (app, sent, events)
    }

    #[test]
    fn enter_adds_only_the_files_marked_with_space() {
        let entry = |path: &str, is_dir| Entry {
            path: PathBuf::from(path),
            is_dir,
            size: None,
        };
        let pending = |app: &App| -> Vec<PathBuf> {
            let jobs = &app.session.pending;
            jobs.iter().map(|job| job.path.clone()).collect()
        };
        // The marked file is in the open folder or in another one.
        for marked in ["/m/a.mkv", "/other/a.mkv"] {
            let (mut app, sent, _events) = attached_app();
            app.current_screen = Screen::FileExplorer;
            app.selection_mode = SelectionMode::File;
            app.dir_entries = vec![entry("/m/sub", true), entry("/m/b.mkv", false)];
            app.selected_files = vec![PathBuf::from(marked)];

            app.explorer_index = 0;
            app.select_explorer_entry();
            assert_eq!(app.current_screen, Screen::FileExplorer);
            assert_eq!(browsed(&sent), [("/m/sub".to_string(), false)]);

            app.explorer_index = 1;
            app.select_explorer_entry();
            assert_eq!(app.current_screen, Screen::FileConfirm);
            assert_eq!(pending(&app), [PathBuf::from(marked)]);
        }
    }

    #[test]
    fn escaping_file_confirm_queues_nothing() {
        let (mut app, sent, _events) = picked_files();
        assert_eq!(app.current_screen, Screen::FileConfirm);
        assert_eq!(remote(&app).pending.len(), 2);

        app.cancel_file_confirm();

        assert_eq!(sent_requests(&sent), vec![]);
        assert_eq!(remote(&app).pending.len(), 0);
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.current_screen, Screen::FileExplorer);
        assert_eq!(
            app.selected_files,
            vec![PathBuf::from("/m/a.mkv"), PathBuf::from("/m/b.mkv")]
        );
    }

    #[test]
    fn confirming_a_file_batch_adds_each_file() {
        let (mut app, sent, _events) = picked_files();

        app.confirm_queued_files();

        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::Add {
                paths: vec!["/m/a.mkv".into(), "/m/b.mkv".into()],
            }]
        );
        assert_eq!(remote(&app).pending.len(), 0);
        assert_eq!(app.queue.jobs.len(), 2);
    }

    #[test]
    fn a_single_file_pick_is_added_at_once() {
        let (mut app, sent, _events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::File;
        app.dir_entries = vec![Entry {
            path: PathBuf::from("/m/one.mkv"),
            is_dir: false,
            size: None,
        }];

        app.select_explorer_entry();

        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::Add {
                paths: vec!["/m/one.mkv".into()],
            }]
        );
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn cancelling_a_folder_scan_while_attached_sends_nothing() {
        let (mut app, sent, _events) = attached_app();

        app.cancel_folder_scan();

        assert_eq!(sent_requests(&sent), vec![]);
    }

    /// An attached app on Track Config for job 7, with job 9 also awaiting tracks.
    fn configuring_tracks() -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_with_ids();
        for job in &mut app.queue.jobs {
            job.status = JobStatus::AwaitingConfig;
        }
        app.queue.jobs[0].track_selection = crate::tracks::TrackSelection {
            audio_indices: vec![1, 2],
            subtitle_indices: vec![4],
            audio_to_opus: vec![2],
        };
        app.queue.config_job_index = 0;
        app.current_screen = Screen::TrackConfig;
        (app, sent, events)
    }

    /// Jobs with these ids and `status`, named after their id.
    fn track_snapshot(
        taken_ms: u64,
        ids: &[u64],
        status: &JobStatus,
    ) -> crate::daemon::client::RemoteSnapshot {
        let paths: Vec<String> = ids.iter().map(|id| format!("/n/{id}.mkv")).collect();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let mut snapshot = snapshot_with(taken_ms, false, &paths);
        snapshot.queue.ids = ids.to_vec();
        for job in &mut snapshot.queue.state.jobs {
            job.status = status.clone();
        }
        snapshot
    }

    /// Track config open on job 7 of `[7, 9]`, with audio track 3 chosen.
    fn editing_job_7(
        status: &JobStatus,
    ) -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        feed(&mut app, &events, track_snapshot(900, &[7, 9], status));
        app.navigate_to_track_config(0);
        app.queue.jobs[0].track_selection.audio_indices = vec![3];
        (app, sent, events)
    }

    fn audio_of(app: &App, id: u64) -> Vec<usize> {
        let index = app.session.ids.iter().position(|&o| o == id).unwrap();
        app.queue.jobs[index].track_selection.audio_indices.clone()
    }

    #[test]
    fn codec_consent_drops_edits_made_for_another_codec() {
        use crate::config::VideoCodec;
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, sent, events) = editing_job_7(&waiting);
        app.step_track_config_job(true);
        assert!(app.has_track_drafts());
        app.queue.jobs[1].track_selection.audio_indices = vec![5];

        let mut snapshot = track_snapshot(901, &[7, 9], &waiting);
        snapshot.live_codec = VideoCodec::Vvc;
        for job in &mut snapshot.queue.state.jobs {
            job.target = None;
        }
        feed(&mut app, &events, snapshot);

        assert!(!app.has_track_drafts());
        assert_eq!(audio_of(&app, 7), Vec::<usize>::new());
        assert_eq!(audio_of(&app, 9), Vec::<usize>::new());
        while sent.try_recv().is_ok() {}
        app.send_track_selection(false);
        let targets: Vec<_> = sent
            .try_iter()
            .filter_map(|request| match request {
                ClientRequest::SetTracks(body) => Some(body["target"].clone()),
                _ => None,
            })
            .collect();
        assert_eq!(targets, [serde_json::json!("vvc")]);
    }

    #[test]
    fn codec_probe_is_daemon_owned() {
        use crate::config::ProbeStatus;
        let (mut app, _sent, events) = attached_app();
        let mut snapshot = snapshot_with(900, false, &[]);
        snapshot.codec_support.vvc_mp4 = ProbeStatus::Available;
        snapshot.codec_support.vvc_mkv = ProbeStatus::MissingEncoder;
        feed(&mut app, &events, snapshot);

        let support = app.session.codec_support;
        assert_eq!(support.vvc_mp4, ProbeStatus::Available);
        assert_eq!(support.vvc_mkv, ProbeStatus::MissingEncoder);
        assert_eq!(support.av2_ivf, ProbeStatus::Checking);
    }

    #[test]
    fn track_edits_survive_a_snapshot_after_switching_files() {
        let waiting = JobStatus::AwaitingConfig;
        for to_queue in [false, true] {
            let (mut app, _sent, events) = editing_job_7(&waiting);
            app.queue.jobs[0].remux_only = true;
            if to_queue {
                app.navigate_to_queue();
            } else {
                app.step_track_config_job(true);
            }

            for taken_ms in [901, 902] {
                feed(
                    &mut app,
                    &events,
                    track_snapshot(taken_ms, &[7, 9], &waiting),
                );
            }

            assert_eq!(audio_of(&app, 7), vec![3]);
            assert!(app.queue.jobs[0].remux_only);
            assert_eq!(
                app.queue.jobs[0].output_path,
                Some(PathBuf::from("/n/7_remux.mkv"))
            );
            assert_eq!(audio_of(&app, 9), Vec::<usize>::new());
            assert!(app.has_track_drafts());
            assert_ne!(
                app.message.as_deref(),
                Some(t(app.config.language, Msg::TracksNotConfirmed))
            );
        }
    }

    #[test]
    fn keeping_dolby_vision_does_not_outlive_a_switch_to_a_hardware_encoder() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, sent, events) = attached_app();
        app.saved_config.encoder = Encoder::SvtAv1;
        let dolby = |taken_ms| {
            let mut snapshot = track_snapshot(taken_ms, &[7, 9], &waiting);
            let job = &mut snapshot.queue.state.jobs[0];
            job.dv_mode = Some(DvMode::ToHdr10);
            job.metadata = Some(crate::analyzer::VideoMetadata {
                width: 3840,
                height: 2160,
                hdr_type: HdrType::DolbyVision,
                dv_profile: Some(8),
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "hevc".into(),
                frame_rate_num: 24,
                frame_rate_den: 1,
                duration_secs: 60.0,
            });
            snapshot
        };
        feed(&mut app, &events, dolby(900));
        app.navigate_to_track_config(0);
        app.queue.jobs[0].dv_mode = Some(DvMode::KeepDolbyVision);
        app.navigate_to_queue();

        app.saved_config.encoder = Encoder::Nvenc;
        feed(&mut app, &events, dolby(901));
        app.navigate_to_track_config(0);
        app.confirm_track_config();

        assert_eq!(app.queue.jobs[0].dv_mode, Some(DvMode::ToHdr10));
        let requests = sent_requests(&sent);
        let Some(ClientRequest::SetTracks(body)) = requests.last() else {
            panic!("expected SetTracks, got {requests:?}");
        };
        assert_eq!(
            body["dv_mode"],
            json!(crate::daemon::api::dv_mode_name(DvMode::ToHdr10))
        );
    }

    #[test]
    fn edits_made_while_a_confirmation_is_in_flight_are_kept() {
        let waiting = JobStatus::AwaitingConfig;
        let answered = |app: &mut App, events: &mpsc::Sender<ClientEvent>| {
            let applied = json!({"applied": 2});
            reply(app, events, RequestKind::SetTracks, Ok(applied));
        };

        // Edited again, then left before the reply.
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.confirm_track_config();
        app.queue.jobs[0].track_selection.audio_indices = vec![3, 4];
        app.navigate_to_queue();
        answered(&mut app, &events);
        assert!(app.has_track_drafts());
        assert_eq!(audio_of(&app, 7), vec![3, 4]);

        // Edited again and still open: the screen stays on the file.
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.confirm_track_config();
        app.queue.jobs[0].track_selection.audio_indices = vec![3, 4];
        answered(&mut app, &events);
        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 0);
        assert!(app.has_track_drafts());

        // Applied to all, then another waiting file edited before the reply.
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.apply_track_config_to_remaining();
        app.step_track_config_job(true);
        app.queue.jobs[1].track_selection.audio_indices = vec![5];
        answered(&mut app, &events);
        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(audio_of(&app, 9), vec![5]);
        assert!(app.has_track_drafts());
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::TracksNotConfirmed))
        );
    }

    #[test]
    fn applying_to_all_keeps_edits_made_to_other_files_before_the_reply() {
        for had_draft in [true, false] {
            let (mut app, _sent, events) = editing_job_7(&JobStatus::AwaitingConfig);
            if had_draft {
                app.step_track_config_job(true);
                app.queue.jobs[1].track_selection.audio_indices = vec![4];
                app.step_track_config_job(false);
            }
            app.apply_track_config_to_remaining();
            app.step_track_config_job(true);
            app.queue.jobs[1].track_selection.audio_indices = vec![5];
            app.navigate_to_queue();
            app.clear_message();

            let applied = json!({"applied": 2});
            reply(&mut app, &events, RequestKind::SetTracks, Ok(applied));

            assert!(app.has_track_drafts(), "earlier draft: {had_draft}");
            assert_eq!(audio_of(&app, 9), vec![5]);
            assert_eq!(
                app.message.as_deref(),
                Some(t(app.config.language, Msg::TracksNotConfirmed)),
                "earlier draft: {had_draft}"
            );
        }
    }

    #[test]
    fn applying_to_all_replaces_an_unchanged_draft_of_another_file() {
        let (mut app, _sent, events) = editing_job_7(&JobStatus::AwaitingConfig);
        app.step_track_config_job(true);
        app.queue.jobs[1].track_selection.audio_indices = vec![4];
        app.step_track_config_job(false);
        app.apply_track_config_to_remaining();

        let applied = json!({"applied": 2});
        reply(&mut app, &events, RequestKind::SetTracks, Ok(applied));

        assert!(!app.has_track_drafts());
        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn closing_waits_for_every_request_and_reports_a_failure() {
        for fails in [false, true] {
            let (mut app, sent, events) = attached_app();
            app.queue.jobs.clear();
            app.session.ids.clear();
            assert!(!app.work_active());
            app.send_to_daemon(ClientRequest::CancelAnalysis);
            app.send_to_daemon(ClientRequest::Cancel);
            let (told, was_told) = mpsc::channel();
            let daemon = std::thread::spawn(move || {
                // Answers only once the user has been told about the wait.
                was_told
                    .recv_timeout(std::time::Duration::from_secs(10))
                    .expect("told");
                let performed: Vec<_> = sent.iter().collect();
                let result = if fails {
                    http_error("disk gone")
                } else {
                    Ok(json!({}))
                };
                let request = RequestKind::Add;
                events.send(ClientEvent::Reply { request, result }).unwrap();
                let working = snapshot_with(u64::MAX, true, &["a.mkv"]);
                events
                    .send(ClientEvent::Snapshot(Box::new(working)))
                    .unwrap();
                events.send(ClientEvent::Finished).unwrap();
                performed
            });

            let outcome = app.finish_requests(|| told.send(()).unwrap());
            drop(told);

            assert_eq!(
                daemon.join().unwrap(),
                [ClientRequest::CancelAnalysis, ClientRequest::Cancel]
            );
            assert_eq!(outcome.is_err(), fails);
            if let Err(error) = outcome {
                assert!(error.contains("disk gone"), "{error}");
            }
            assert!(app.work_active(), "the last snapshot counts");
        }
    }

    #[test]
    fn leaving_a_ready_job_just_confirmed_does_not_say_it_is_unconfirmed() {
        let (mut app, _sent, events) = editing_job_7(&JobStatus::Ready);
        app.clear_message();
        app.confirm_track_config();
        app.navigate_to_queue();
        assert_eq!(app.message, None);
        reply(&mut app, &events, RequestKind::SetTracks, Ok(json!({})));
        assert!(!app.has_track_drafts());
    }

    #[test]
    fn a_draft_the_daemon_already_has_is_dropped() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.navigate_to_queue();

        let mut applied = track_snapshot(901, &[7, 9], &JobStatus::Ready);
        applied.queue.state.jobs[0].track_selection.audio_indices = vec![3];
        feed(&mut app, &events, applied);

        assert!(!app.has_track_drafts());
    }

    #[test]
    fn a_file_finished_while_its_tracks_are_open_gives_no_advice_to_reopen_it() {
        let (mut app, _sent, events) = editing_job_7(&JobStatus::Ready);
        app.clear_message();
        let mut finished = track_snapshot(901, &[7, 9], &JobStatus::Ready);
        finished.queue.state.jobs[0].status = JobStatus::Done;
        feed(&mut app, &events, finished);

        assert!(matches!(app.queue.jobs[0].status, JobStatus::Done));
        app.navigate_to_queue();
        assert_eq!(app.message, None);
        assert!(!app.has_track_drafts());
    }

    #[test]
    fn undoing_a_track_edit_later_removes_the_draft() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.navigate_to_queue();
        feed(&mut app, &events, track_snapshot(901, &[7, 9], &waiting));

        app.navigate_to_track_config(0);
        app.queue.jobs[0].track_selection.audio_indices.clear();
        feed(&mut app, &events, track_snapshot(902, &[7, 9], &waiting));
        assert_eq!(audio_of(&app, 7), Vec::<usize>::new());
        app.navigate_to_queue();

        assert!(!app.has_track_drafts());
    }

    #[test]
    fn returning_to_the_queue_keeps_the_highlighted_file() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = attached_app();
        feed(&mut app, &events, track_snapshot(900, &[7, 8, 9], &waiting));
        app.navigate_to_queue();
        app.queue_cursor = 2;

        app.configure_next_job();
        assert_eq!(app.queue.config_job_index, 2);
        app.navigate_to_queue();
        assert_eq!(app.queue_cursor, 2);

        app.configure_next_job();
        app.step_track_config_job(false);
        app.navigate_to_queue();
        assert_eq!(app.queue_cursor, 1);

        app.navigate_to_home();
        app.navigate_to_queue();
        assert_eq!(app.queue_cursor, 1);

        app.queue_cursor = 2;
        app.navigate_to_home();
        app.queue.jobs.truncate(1);
        app.navigate_to_queue();
        assert_eq!(app.queue_cursor, 0);
        app.queue.jobs.clear();
        app.navigate_to_queue();
        assert_eq!(app.queue_cursor, 0);
    }

    #[test]
    fn a_track_draft_follows_its_job_when_the_queue_reorders() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.navigate_to_queue();

        feed(&mut app, &events, track_snapshot(901, &[9, 7], &waiting));
        assert_eq!(audio_of(&app, 7), vec![3]);
        assert_eq!(audio_of(&app, 9), Vec::<usize>::new());

        feed(&mut app, &events, track_snapshot(902, &[9], &waiting));
        assert_eq!(audio_of(&app, 9), Vec::<usize>::new());
        assert!(!app.has_track_drafts());
    }

    #[test]
    fn an_unedited_job_takes_the_daemons_choices() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = attached_app();
        feed(&mut app, &events, track_snapshot(900, &[7, 9], &waiting));
        app.navigate_to_track_config(0);
        app.navigate_to_queue();

        let mut newer = track_snapshot(901, &[7, 9], &waiting);
        newer.queue.state.jobs[0].track_selection.audio_indices = vec![5];
        feed(&mut app, &events, newer);

        assert_eq!(audio_of(&app, 7), vec![5]);
    }

    #[test]
    fn a_daemon_restart_drops_track_drafts() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.navigate_to_queue();

        let mut restarted = track_snapshot(901, &[7, 9], &waiting);
        restarted.instance = remote(&app).instance + 1;
        feed(&mut app, &events, restarted);

        assert!(!app.has_track_drafts());
        assert_eq!(audio_of(&app, 7), Vec::<usize>::new());
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::DaemonRestartedEditDiscarded))
        );
    }

    #[test]
    fn confirming_or_starting_a_job_drops_its_draft() {
        let waiting = JobStatus::AwaitingConfig;
        for apply_to_remaining in [false, true] {
            let (mut app, _sent, events) = editing_job_7(&waiting);
            app.step_track_config_job(true);
            app.queue.jobs[1].track_selection.audio_indices = vec![4];
            app.send_track_selection(apply_to_remaining);
            reply(
                &mut app,
                &events,
                RequestKind::SetTracks,
                Ok(json!({"applied": 2})),
            );
            // The other file keeps its draft unless it was confirmed too.
            assert_eq!(app.has_track_drafts(), !apply_to_remaining);
            assert_eq!(audio_of(&app, 7), vec![3]);
            assert_eq!(app.current_screen == Screen::Queue, apply_to_remaining);
        }

        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.navigate_to_queue();
        let encoding = JobStatus::Encoding { progress: 1.0 };
        feed(&mut app, &events, track_snapshot(901, &[7, 9], &encoding));
        assert_eq!(audio_of(&app, 7), Vec::<usize>::new());
        assert!(!app.has_track_drafts());
    }

    #[test]
    fn refused_track_choices_are_kept_with_the_reason() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, _sent, events) = editing_job_7(&waiting);
        app.confirm_track_config();
        reply(&mut app, &events, RequestKind::SetTracks, http_error("no"));
        feed(&mut app, &events, track_snapshot(901, &[7, 9], &waiting));

        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(audio_of(&app, 7), vec![3]);
        assert_eq!(app.message.as_deref(), Some("no"));
    }

    #[test]
    fn leaving_a_ready_job_with_changes_says_they_are_not_applied() {
        let (mut app, _sent, _events) = editing_job_7(&JobStatus::Ready);
        app.navigate_to_queue();
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::TracksNotConfirmed))
        );

        app.clear_message();
        app.navigate_to_track_config(1);
        app.navigate_to_queue();
        assert_eq!(app.message, None);
    }

    #[test]
    fn confirming_tracks_posts_the_selection() {
        let (mut app, sent, events) = configuring_tracks();

        app.confirm_track_config();
        app.confirm_track_config();

        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::SetTracks(json!({
                "id": 7,
                "audio_indices": [1, 2],
                "audio_to_opus": [2],
                "subtitle_indices": [4],
                "remux_only": false,
                "dv_mode": null,
                "apply_to_remaining": false,
                "target": "av1",
            }))]
        );
        assert_eq!(app.queue.config_job_index, 0);
        assert!(!app.encoding_active);

        reply(
            &mut app,
            &events,
            RequestKind::SetTracks,
            Ok(json!({"applied": 1})),
        );

        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 1);
        assert!(matches!(app.queue.jobs[0].status, JobStatus::Ready));
    }

    #[test]
    fn refused_tracks_return_to_the_queue_with_the_error() {
        let (mut app, sent, events) = configuring_tracks();
        app.confirm_track_config();
        let _ = sent_requests(&sent);

        reply(
            &mut app,
            &events,
            RequestKind::SetTracks,
            http_error("job is not editable"),
        );

        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(app.message.as_deref(), Some("job is not editable"));
        assert_eq!(app.message_kind, MessageKind::Error);

        app.queue.config_job_index = 0;
        app.current_screen = Screen::TrackConfig;
        app.confirm_track_config();
        assert_eq!(sent_requests(&sent).len(), 1);
    }

    fn press(app: &mut App, key: char) {
        crate::handle_key(app, KeyCode::Char(key));
    }

    /// Jobs 7 and up, ended with these statuses, on `screen`.
    fn ended_jobs(
        screen: Screen,
        statuses: Vec<JobStatus>,
    ) -> (App, Receiver<ClientRequest>, mpsc::Sender<ClientEvent>) {
        let (mut app, sent, events) = attached_app();
        let ids: Vec<u64> = (7..).take(statuses.len()).collect();
        let mut snapshot = track_snapshot(900, &ids, &JobStatus::Done);
        for (job, status) in snapshot.queue.state.jobs.iter_mut().zip(statuses) {
            job.status = status;
        }
        feed(&mut app, &events, snapshot);
        app.clear_message();
        app.queue_cursor = 0;
        app.finish_cursor = 0;
        app.current_screen = screen;
        (app, sent, events)
    }

    fn failed() -> JobStatus {
        JobStatus::Error {
            message: "ffmpeg failed".into(),
        }
    }

    fn cancelled() -> JobStatus {
        JobStatus::Skipped {
            reason: "Cancelled".into(),
        }
    }

    #[test]
    fn r_retries_the_highlighted_file() {
        for screen in [Screen::Queue, Screen::Finish] {
            let statuses = vec![JobStatus::Done, failed(), cancelled()];
            let (mut app, sent, _events) = ended_jobs(screen, statuses);
            press(&mut app, 'r');
            assert_eq!(sent_requests(&sent), [], "a converted file");
            crate::handle_key(&mut app, KeyCode::Down);
            press(&mut app, 'r');
            assert_eq!(sent_requests(&sent), [ClientRequest::Retry(vec![8])]);
        }
    }

    #[test]
    fn capital_r_retries_every_failed_or_cancelled_file() {
        for screen in [Screen::Queue, Screen::Finish] {
            let statuses = vec![JobStatus::Done, failed(), cancelled(), failed()];
            let (mut app, sent, _events) = ended_jobs(screen, statuses);
            app.queue.jobs[3].source_deleted = true;
            press(&mut app, 'R');
            assert_eq!(sent_requests(&sent), [ClientRequest::Retry(vec![8, 9])]);
            // One file is what `r` is for.
            app.queue.jobs[2].status = JobStatus::Done;
            press(&mut app, 'R');
            assert_eq!(sent_requests(&sent), []);
        }
    }

    #[test]
    fn retrying_from_results_opens_the_queue() {
        let statuses = vec![JobStatus::Done, failed()];
        let (mut app, _sent, events) = ended_jobs(Screen::Finish, statuses);
        app.finish_cursor = 1;
        press(&mut app, 'r');
        assert_eq!(app.current_screen, Screen::Finish);
        let none = Ok(json!({"retried": 0, "refused": 1}));
        reply(&mut app, &events, RequestKind::Retry, none);
        assert_eq!(app.current_screen, Screen::Finish);
        let one = Ok(json!({"retried": 1, "refused": 0}));
        reply(&mut app, &events, RequestKind::Retry, one);
        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(app.queue_cursor, 1, "the retried file stays highlighted");
    }

    #[test]
    fn refused_retries_are_reported() {
        let (mut app, _sent, events) = ended_jobs(Screen::Queue, vec![failed(), failed()]);
        let all = Ok(json!({"retried": 2, "refused": 0}));
        reply(&mut app, &events, RequestKind::Retry, all);
        assert_eq!(app.message, None);
        let some = Ok(json!({"retried": 1, "refused": 3}));
        reply(&mut app, &events, RequestKind::Retry, some);
        let expected = t(app.config.language, Msg::RetryRefused).replace("{n}", "3");
        assert_eq!(app.message, Some(expected));
        assert!(app.message_expiry.is_some());
    }

    /// Jobs `[7, 9]` with the one at `current` being encoded.
    fn encoding_snapshot(taken_ms: u64, current: usize) -> crate::daemon::client::RemoteSnapshot {
        let mut snapshot = track_snapshot(taken_ms, &[7, 9], &JobStatus::Ready);
        snapshot.encoding_active = true;
        snapshot.queue.state.current_job_index = current;
        snapshot.queue.state.jobs[current].status = JobStatus::Encoding { progress: 5.0 };
        snapshot
    }

    #[test]
    fn s_asks_before_skipping_the_file_being_encoded() {
        let (mut app, sent, events) = attached_app();
        feed(&mut app, &events, encoding_snapshot(900, 0));
        app.current_screen = Screen::Queue;
        app.queue_cursor = 1;
        press(&mut app, 'S');
        assert_eq!(
            app.confirm_dialog,
            Some((ConfirmAction::SkipFile(7), false))
        );
        assert_eq!(sent_requests(&sent), []);
        press(&mut app, 'y');
        assert_eq!(sent_requests(&sent), [ClientRequest::Skip(7)]);

        app.encoding_active = false;
        press(&mut app, 'S');
        assert_eq!(app.confirm_dialog, None);
    }

    #[test]
    fn the_skip_dialog_closes_when_its_file_finishes() {
        let (mut app, sent, events) = attached_app();
        feed(&mut app, &events, encoding_snapshot(900, 0));
        app.current_screen = Screen::Queue;
        press(&mut app, 'S');
        feed(&mut app, &events, encoding_snapshot(901, 0));
        assert!(app.confirm_dialog.is_some());
        feed(&mut app, &events, encoding_snapshot(902, 1));
        assert_eq!(app.confirm_dialog, None);
        press(&mut app, 'y');
        assert_eq!(sent_requests(&sent), []);

        press(&mut app, 'S');
        let mut restarted = encoding_snapshot(1, 1);
        restarted.instance = 2;
        feed(&mut app, &events, restarted);
        assert_eq!(app.confirm_dialog, None);
    }

    #[test]
    fn applying_to_the_rest_asks_first() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, sent, events) = editing_job_7(&waiting);
        let _ = sent_requests(&sent);
        press(&mut app, 'A');
        let asked = Some((ConfirmAction::ApplyToRemaining(7), false));
        assert_eq!(app.confirm_dialog, asked);
        crate::handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.confirm_dialog, None);
        assert_eq!(sent_requests(&sent), [], "No is the default");

        // Another file becoming ready to configure does not close the question.
        press(&mut app, 'A');
        feed(
            &mut app,
            &events,
            track_snapshot(901, &[7, 9, 11], &waiting),
        );
        assert_eq!(app.confirm_dialog, asked);
        press(&mut app, 'y');
        let requests = sent_requests(&sent);
        let [ClientRequest::SetTracks(body)] = requests.as_slice() else {
            panic!("expected one SetTracks, got {requests:?}");
        };
        assert_eq!(body["id"], json!(7));
        assert_eq!(body["apply_to_remaining"], json!(true));
    }

    #[test]
    fn a_question_about_the_rest_closes_when_it_no_longer_applies() {
        let waiting = JobStatus::AwaitingConfig;
        let open = || {
            let (mut app, sent, events) = editing_job_7(&waiting);
            press(&mut app, 'A');
            assert!(app.confirm_dialog.is_some());
            let _ = sent_requests(&sent);
            (app, sent, events)
        };
        // The daemon restarted.
        let (mut app, _sent, events) = open();
        let mut restarted = track_snapshot(1, &[7, 9], &waiting);
        restarted.instance = 2;
        feed(&mut app, &events, restarted);
        assert_eq!(app.confirm_dialog, None);
        // The open file was removed, or is the only one left.
        for ids in [&[9, 11][..], &[7]] {
            let (mut app, sent, events) = open();
            feed(&mut app, &events, track_snapshot(901, ids, &waiting));
            assert_eq!(app.confirm_dialog, None, "{ids:?}");
            press(&mut app, 'y');
            assert_eq!(sent_requests(&sent), []);
        }
        // With no other waiting file there is nothing to ask.
        let (mut app, sent, _events) = open();
        app.confirm_dialog = None;
        app.queue.jobs[1].status = JobStatus::Ready;
        press(&mut app, 'A');
        assert_eq!(app.confirm_dialog, None);
        assert_eq!(sent_requests(&sent), []);
    }

    #[test]
    fn a_question_about_the_rest_closes_when_another_file_opens() {
        let waiting = JobStatus::AwaitingConfig;
        let (mut app, sent, events) = attached_app();
        feed(
            &mut app,
            &events,
            track_snapshot(900, &[7, 9, 11], &waiting),
        );
        app.navigate_to_track_config(0);
        app.confirm_track_config();
        press(&mut app, 'A');
        assert!(app.confirm_dialog.is_some());
        let _ = sent_requests(&sent);

        let done = Ok(json!({"applied": 1}));
        reply(&mut app, &events, RequestKind::SetTracks, done);

        assert_eq!(app.queue.config_job_index, 1);
        assert_eq!(app.confirm_dialog, None);
        press(&mut app, 'y');
        assert_eq!(sent_requests(&sent), []);
    }

    #[test]
    fn the_prompt_counts_files_with_different_tracks() {
        let with = |audio: &[Option<&str>], subtitles: &[Option<&str>]| {
            let mut job = EncodingJob::new(PathBuf::from("a.mkv"));
            for tag in audio {
                job.audio_tracks.push(crate::tracks::AudioTrack {
                    index: job.audio_tracks.len(),
                    language: tag.map(str::to_owned),
                    codec: "aac".into(),
                    channels: None,
                    channel_layout: None,
                    title: None,
                    bitrate: None,
                    sample_rate: None,
                });
            }
            for tag in subtitles {
                job.subtitle_tracks.push(crate::tracks::SubtitleTrack {
                    index: 10 + job.subtitle_tracks.len(),
                    language: tag.map(str::to_owned),
                    codec: "subrip".into(),
                    title: None,
                    forced: false,
                    external: None,
                    external_stream: 0,
                });
            }
            job
        };
        let (en, it, odd) = (Some("eng"), Some("ita"), Some("xx-made-up"));
        let open = with(&[en, it, odd, None], &[en]);
        for (other, differs) in [
            (with(&[en, it, odd, None], &[en]), 0),
            (with(&[Some("en"), Some("it"), odd, None], &[Some("EN")]), 0),
            (with(&[it, en, odd, None], &[en]), 1),
            (with(&[en, it, odd, None, en], &[]), 1),
            (with(&[en, it, odd, None], &[en, it]), 1),
            (with(&[en, it, Some("yy"), None], &[en]), 1),
            (with(&[en, it, odd, odd], &[en]), 1),
        ] {
            assert_eq!(differing_layouts(&open, &[&other]), differs, "{other:?}");
        }
        assert_eq!(differing_layouts(&open, &[&open, &with(&[], &[])]), 1);
    }

    #[test]
    fn applying_tracks_to_the_rest_while_attached_lets_the_daemon_apply_them() {
        let (mut app, sent, events) = configuring_tracks();

        app.apply_track_config_to_remaining();

        let requests = sent_requests(&sent);
        assert_eq!(requests.len(), 1);
        let ClientRequest::SetTracks(body) = &requests[0] else {
            panic!("expected SetTracks, got {requests:?}");
        };
        assert_eq!(body["id"], json!(7));
        assert_eq!(body["apply_to_remaining"], json!(true));
        assert!(matches!(
            app.queue.jobs[1].status,
            JobStatus::AwaitingConfig
        ));

        reply(
            &mut app,
            &events,
            RequestKind::SetTracks,
            Ok(json!({"applied": 2})),
        );

        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(
            app.message.as_deref(),
            Some(
                t(app.config.language, Msg::TracksApplied)
                    .replace("{n}", "2")
                    .as_str()
            )
        );
    }

    #[test]
    fn abandoning_track_config_while_attached_keeps_the_daemon_jobs_and_rips() {
        let root =
            std::env::temp_dir().join(format!("av1c-attached-abandon-{}", std::process::id()));
        let file = crate::disc::staging::staged_rip(&root, u32::MAX - 1);
        let (mut app, sent, _events) = configuring_tracks();
        app.config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
        app.queue.jobs[0].path.clone_from(&file);
        app.queue.jobs[0].temporary = true;

        app.navigate_to_queue();

        assert!(file.exists());
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(sent_requests(&sent), vec![]);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_disconnected_request_never_changes_the_queue_locally() {
        let (mut app, sent, _events) = attached_app();
        app.queue.jobs[0].status = JobStatus::Ready;
        app.queue.jobs[1].status = JobStatus::Done;
        drop(sent);
        app.remove_job(0);
        app.clear_finished();
        app.cancel_encoding();
        assert_eq!(app.queue.jobs.len(), 2);
        assert!(matches!(app.queue.jobs[0].status, JobStatus::Ready));
        assert!(matches!(app.queue.jobs[1].status, JobStatus::Done));
        assert!(!app.encoding_active);
    }

    #[test]
    fn disc_actions_while_attached_go_to_the_daemon() {
        let (mut app, sent, events) = attached_app();

        app.start_disc_flow();
        assert_eq!(sent_requests(&sent), vec![ClientRequest::DiscsList]);
        assert_eq!(app.current_screen, Screen::DiscDrives);
        assert_eq!(app.disc_state, DiscState::Discovering);

        reply(
            &mut app,
            &events,
            RequestKind::DiscsList,
            Ok(json!({"drives": [{"id": 3, "name": "BD-RE", "disc_label": "MOVIE"}]})),
        );
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::DiscsScan(json!({"drive": 3}))]
        );
        assert_eq!(app.current_screen, Screen::DiscTitles);

        app.scan_disc_folder(Path::new("/srv/discs/MOVIE"));
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::DiscsScan(
                json!({"folder": "/srv/discs/MOVIE"})
            )]
        );

        app.disc_state = DiscState::Ready;
        app.disc_source = Some(DiscSource::Drive(crate::disc::DiscDrive {
            id: 3,
            name: "BD-RE".into(),
            disc_label: Some("MOVIE".into()),
        }));
        app.disc_selected = vec![2, 0];
        app.start_disc_rip();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::DiscsRip(
                json!({"drive": 3, "titles": [2, 0]})
            )]
        );
        assert_eq!(app.current_screen, Screen::Queue);
        assert_eq!(app.queue.jobs.len(), 2);

        let mut ripping = snapshot_with(901, false, &[]);
        ripping.disc.active = true;
        feed(&mut app, &events, ripping);
        app.cancel_disc_operation();
        assert_eq!(sent_requests(&sent), vec![ClientRequest::DiscsCancel]);
    }

    /// The `DiscsRip` body an attached app sends for `source` with titles `[3]`.
    fn rip_body(source: DiscSource) -> Option<Value> {
        let (mut app, sent, _events) = attached_app();
        app.disc_state = DiscState::Ready;
        app.disc_source = Some(source);
        app.disc_selected = vec![3];
        app.start_disc_rip();
        match sent_requests(&sent).as_slice() {
            [ClientRequest::DiscsRip(body)] => Some(body.clone()),
            [] => None,
            other => panic!("unexpected requests {other:?}"),
        }
    }

    #[test]
    fn the_rip_body_names_the_scanned_source_the_daemon_checks() {
        let drive = DiscDrive {
            id: 0,
            name: "BD-RE".into(),
            disc_label: None,
        };
        let folder = std::env::temp_dir().canonicalize().unwrap();
        for source in [DiscSource::Drive(drive), DiscSource::Folder(folder)] {
            let body = rip_body(source.clone()).expect("a rip request");
            let mut state = crate::daemon::state::DaemonState::new(AppConfig::default());
            state.disc.scanned_source = Some(source);
            state.disc.titles = vec![DiscTitle {
                id: 3,
                name: "Feature".into(),
                duration: std::time::Duration::ZERO,
                size_bytes: 0,
                chapters: 0,
                tracks: Vec::new(),
            }];
            let shared = Arc::new(std::sync::Mutex::new(state));
            let (tx, _rx) = mpsc::channel();

            let (status, reply) = crate::daemon::api::discs_rip(&shared, &tx, &body);

            // No output directory: refused after the source and title checks pass.
            assert_eq!(
                (status, &reply["error"]),
                (
                    400,
                    &json!(
                        crate::disc::DiscError::NoDestination
                            .message(crate::i18n::Language::English)
                    )
                ),
                "{body}"
            );
        }
    }

    #[test]
    fn a_rip_without_a_scanned_source_sends_nothing() {
        let (mut app, sent, _events) = attached_app();
        app.disc_state = DiscState::Ready;
        app.disc_selected = vec![3];

        app.start_disc_rip();

        assert_eq!(sent_requests(&sent), vec![]);
    }

    #[test]
    fn a_snapshot_carries_the_session_clock() {
        let (mut app, _sent, events) = attached_app();
        let mut idle = snapshot_with(901, false, &["/n/a.mkv"]);
        idle.elapsed_secs = Some(90);
        feed(&mut app, &events, idle);
        assert_eq!(
            app.queue.elapsed_time(),
            Some(std::time::Duration::from_secs(90))
        );

        let mut encoding = snapshot_with(902, true, &["/n/a.mkv"]);
        encoding.elapsed_secs = Some(90);
        feed(&mut app, &events, encoding);
        assert!(app.queue.elapsed_time().unwrap() >= std::time::Duration::from_secs(90));
        assert!(app.queue.end_time.is_none());

        feed(&mut app, &events, snapshot_with(903, false, &["/n/a.mkv"]));
        assert_eq!(app.queue.elapsed_time(), None);
    }

    #[test]
    fn a_second_folder_pick_waits_for_the_first_preview() {
        let (mut app, sent, _events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::Folder;
        app.scan_folder(Path::new("/srv/a"), false);
        let _ = sent_requests(&sent);

        app.scan_folder(Path::new("/srv/b"), false);

        assert_eq!(sent_requests(&sent), vec![]);
        assert!(app.folder_scan_active());
    }

    #[test]
    fn a_cancelled_preview_reply_is_ignored() {
        let (mut app, sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::Folder;
        app.scan_folder(Path::new("/srv/a"), false);
        app.cancel_folder_scan();
        assert!(!app.folder_scan_active());
        app.scan_folder(Path::new("/srv/b"), false);
        let _ = sent_requests(&sent);

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/srv/a/1.mkv", "/srv/a/2.mkv"]})),
        );
        assert_eq!(app.current_screen, Screen::FileExplorer);
        assert_eq!(app.queue.jobs.len(), 2);
        assert!(app.folder_scan_active());

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": ["/srv/b/1.mkv", "/srv/b/2.mkv"]})),
        );
        assert_eq!(app.current_screen, Screen::FileConfirm);
        assert_eq!(app.queue.jobs[2].path, PathBuf::from("/srv/b/1.mkv"));
        app.confirm_queued_files();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::AddFolder {
                path: "/srv/b".into(),
                mode: "folder",
            }]
        );
    }

    #[test]
    fn a_tracks_reply_marks_the_confirmed_job_after_stepping_away() {
        let (mut app, sent, events) = configuring_tracks();
        app.confirm_track_config();
        let _ = sent_requests(&sent);
        app.step_track_config_job(true);
        assert_eq!(app.queue.config_job_index, 1);

        reply(
            &mut app,
            &events,
            RequestKind::SetTracks,
            Ok(json!({"applied": 1})),
        );

        assert!(matches!(app.queue.jobs[0].status, JobStatus::Ready));
        assert!(matches!(
            app.queue.jobs[1].status,
            JobStatus::AwaitingConfig
        ));
        assert_eq!(app.queue.config_job_index, 1);
        assert_eq!(app.current_screen, Screen::TrackConfig);
    }

    #[test]
    fn reconnecting_asks_again_whether_host_settings_are_editable() {
        let (mut app, sent, events) = attached_app();
        events
            .send(ClientEvent::Unreachable("refused".into()))
            .unwrap();
        events.send(ClientEvent::Reachable).unwrap();

        app.process_client_events();

        assert_eq!(sent_requests(&sent), vec![ClientRequest::SettingsAccess]);
    }

    #[test]
    fn the_explorer_keeps_its_rows_until_the_daemon_lists_the_folder() {
        let (mut app, sent, _events) = attached_app();
        let row = Entry {
            path: PathBuf::from("/srv/old.mkv"),
            is_dir: false,
            size: None,
        };
        app.dir_entries = vec![row.clone()];
        app.current_dir = PathBuf::from("/srv/new");

        app.refresh_dir_entries();

        assert_eq!(app.dir_entries, vec![row]);
        assert_eq!(sent_requests(&sent).len(), 1);
    }

    #[test]
    fn leaving_the_disc_screen_while_unreachable_sends_nothing() {
        let (mut app, sent, events) = attached_app();
        let mut listing = snapshot_with(901, false, &[]);
        listing.disc.active = true;
        listing.disc.listing = true;
        feed(&mut app, &events, listing);
        app.current_screen = Screen::DiscDrives;
        events
            .send(ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();

        app.leave_disc_screen();

        assert_eq!(sent_requests(&sent), vec![]);
        assert_eq!(app.current_screen, Screen::Home);
    }

    #[test]
    fn opening_settings_while_attached_loads_the_daemon_config() {
        let (mut app, sent, events) = attached_app();

        app.navigate_to_configuration();
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::SettingsAccess, ClientRequest::SettingsGet]
        );
        assert_eq!(app.current_screen, Screen::Configuration);

        let mut daemon_config = AppConfig::default();
        daemon_config.output.suffix = "_daemon".into();
        daemon_config.daemon.port = 9123;
        let mut body = serde_json::to_value(&daemon_config).unwrap();
        body["daemon"]["auth_token"] = json!("");
        reply(
            &mut app,
            &events,
            RequestKind::SettingsGet,
            Ok(body.clone()),
        );

        assert_eq!(app.config.output.suffix, "_daemon");
        assert_eq!(app.config.daemon.port, 9123);
        assert!(!app.config_is_dirty());

        app.config.output.suffix = "_mine".into();
        reply(&mut app, &events, RequestKind::SettingsGet, Ok(body));
        assert_eq!(app.config.output.suffix, "_mine");
        assert!(app.config_is_dirty());
    }

    #[test]
    fn a_remote_attach_marks_host_settings_read_only() {
        let (mut app, _sent, events) = attached_app();

        reply(
            &mut app,
            &events,
            RequestKind::SettingsAccess,
            Ok(json!({"local": false})),
        );
        assert!(app.host_settings_read_only());

        reply(
            &mut app,
            &events,
            RequestKind::SettingsAccess,
            Ok(json!({"local": true})),
        );
        assert!(!app.host_settings_read_only());
    }

    #[test]
    fn quitting_during_work_still_asks_about_unsaved_settings() {
        for screen in [
            Screen::Configuration,
            Screen::Dependencies,
            Screen::FileExplorer,
        ] {
            let (mut app, sent, _) = attached_app();
            app.current_screen = screen;
            app.selection_mode = SelectionMode::SettingFolder;
            app.encoding_active = true;
            app.config.quality.vmaf_enabled = !app.config.quality.vmaf_enabled;
            app.request_exit();
            assert!(!app.should_quit);
            assert_eq!(app.confirm_dialog, Some((ConfirmAction::ExitApp, false)));
            assert!(sent.try_recv().is_err());
        }
    }

    #[test]
    fn attaching_to_an_idle_daemon_opens_on_home() {
        let (session, _sent, _events) = session();
        let (first, _) = daemon_snapshot(false);

        let app = App::attached(AppConfig::default(), session, &first);

        assert_eq!(app.current_screen, Screen::Home);
        assert!(!app.encoding_active);
        assert_eq!(app.queue.jobs.len(), 2);
        let remote = &app.session;
        assert!(!remote.was_encoding);
        assert!(remote.reachable);
    }

    #[test]
    fn active_disc_work_blocks_the_finish_screen() {
        let mut app = empty_app();
        app.session.disc_active = true;
        app.current_screen = Screen::Queue;

        app.navigate_to_finish();

        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn unfinished_jobs_block_the_finish_screen() {
        let mut app = empty_app();
        app.current_screen = Screen::Queue;
        app.queue
            .jobs
            .push(EncodingJob::new(PathBuf::from("waiting.mkv")));

        app.navigate_to_finish();

        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn an_empty_queue_blocks_the_finish_screen() {
        let mut app = empty_app();
        app.current_screen = Screen::Queue;

        app.navigate_to_finish();

        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn a_late_title_keeps_the_queue_open_after_an_encode() {
        let (mut app, _, events) = attached_app();
        feed(&mut app, &events, snapshot_with(900, true, &["active.mkv"]));
        app.navigate_to_queue();
        let mut next = snapshot_with(901, false, &["active.mkv", "late.mkv"]);
        next.queue.state.jobs[0].status = JobStatus::Done;
        next.queue.state.jobs[1].status = JobStatus::Ready;
        feed(&mut app, &events, next);
        assert_eq!(app.current_screen, Screen::Queue);
        assert!(matches!(app.queue.jobs[1].status, JobStatus::Ready));
    }

    #[test]
    fn only_the_job_being_encoded_is_closed_to_track_changes() {
        let mut app = empty_app();
        let mut awaiting = EncodingJob::new(PathBuf::from("a.mkv"));
        awaiting.status = JobStatus::AwaitingConfig;
        let mut ready = EncodingJob::new(PathBuf::from("b.mkv"));
        ready.status = JobStatus::Ready;
        let mut encoding = EncodingJob::new(PathBuf::from("c.mkv"));
        encoding.status = JobStatus::Ready;
        app.queue.jobs = vec![awaiting, ready, encoding];
        app.encoding_active = true;
        app.queue.current_job_index = 2;
        assert!(app.is_track_configurable(0));
        assert!(app.is_track_configurable(1));
        assert!(!app.is_track_configurable(2));
    }

    #[test]
    fn a_selects_every_title_then_clears_them() {
        let mut app = empty_app();
        app.disc_titles = (0..3)
            .map(|id| crate::disc::DiscTitle {
                id,
                name: format!("Title {id}"),
                duration: std::time::Duration::from_mins(20),
                size_bytes: 0,
                chapters: 0,
                tracks: Vec::new(),
            })
            .collect();
        app.disc_selected = vec![1];
        app.toggle_all_disc_titles();
        assert_eq!(app.disc_selected, vec![0, 1, 2]);
        app.toggle_all_disc_titles();
        assert_eq!(app.disc_selected, Vec::<u32>::new());
    }

    #[test]
    fn space_off_a_subfolder_selects_the_open_folder() {
        let dir = std::env::temp_dir();
        let (mut app, sent, events) = attached_app();
        app.selection_mode = SelectionMode::Folder;
        app.current_screen = Screen::FileExplorer;
        reply(
            &mut app,
            &events,
            RequestKind::Browse,
            Ok(json!({"path": dir, "parent": "/"})),
        );

        app.select_explorer_entry();

        assert_eq!(app.current_dir, dir);
        assert!(app.folder_scan_active());
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::AddPreview {
                path: dir.to_string_lossy().into_owned(),
                mode: "folder"
            }]
        );
        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Ok(json!({"files": []})),
        );
        assert!(!app.folder_scan_active());
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::NoVideoFiles))
        );
    }

    #[test]
    fn track_confirmation_changes_only_configurable_jobs() {
        let (mut app, sent, events) = attached_app();
        let mut active = EncodingJob::new(PathBuf::from("active.mkv"));
        active.status = JobStatus::Encoding { progress: 50.0 };
        let mut waiting = EncodingJob::new(PathBuf::from("waiting.mkv"));
        waiting.status = JobStatus::AwaitingConfig;
        app.queue.jobs = vec![active, waiting];
        app.encoding_active = true;

        app.queue.config_job_index = 0;
        app.confirm_track_config();
        assert!(matches!(
            app.queue.jobs[0].status,
            JobStatus::Encoding { .. }
        ));

        assert!(sent.try_recv().is_err());
        app.queue.config_job_index = 1;
        app.confirm_track_config();
        assert!(matches!(sent.try_recv(), Ok(ClientRequest::SetTracks(_))));
        reply(&mut app, &events, RequestKind::SetTracks, Ok(json!({})));
        assert!(matches!(app.queue.jobs[1].status, JobStatus::Ready));
    }

    #[test]
    fn track_confirmation_wraps_around_to_earlier_unconfigured_jobs() {
        let mut app = empty_app();
        app.queue.jobs = ["a.mkv", "b.mkv", "c.mkv"]
            .iter()
            .map(|name| {
                let mut job = EncodingJob::new(PathBuf::from(name));
                job.status = JobStatus::AwaitingConfig;
                job
            })
            .collect();
        app.queue.config_job_index = 2;
        app.current_screen = Screen::TrackConfig;
        app.session.ids = vec![1, 2, 3];
        app.session.tracks_in_flight = Some(sent_tracks(3, false));
        app.tracks_applied(&json!({}));
        assert_eq!(app.queue.config_job_index, 0);
        assert!(!app.encoding_active);
    }

    #[test]
    fn queue_enter_opens_the_highlighted_awaiting_job() {
        let mut app = empty_app();
        let mut first = EncodingJob::new(PathBuf::from("first.mkv"));
        first.status = JobStatus::AwaitingConfig;
        let mut second = EncodingJob::new(PathBuf::from("second.mkv"));
        second.status = JobStatus::AwaitingConfig;
        app.queue.jobs = vec![first, second];
        app.queue_cursor = 1;

        app.configure_next_job();

        assert_eq!(app.queue.config_job_index, 1);
        assert_eq!(app.current_screen, Screen::TrackConfig);
    }

    /// A snapshot of one job with `status`, taken at `taken_ms`.
    fn snapshot_of_status(
        taken_ms: u64,
        encoding: bool,
        status: JobStatus,
    ) -> crate::daemon::client::RemoteSnapshot {
        let mut snapshot = snapshot_with(taken_ms, encoding, &["/n/a.mkv"]);
        snapshot.queue.state.jobs[0].status = status;
        snapshot
    }

    #[test]
    fn an_encode_ending_on_settings_or_the_explorer_keeps_the_screen() {
        for screen in [Screen::Configuration, Screen::FileExplorer] {
            let (mut app, _sent, events) = attached_app();
            feed(&mut app, &events, snapshot_with(900, true, &["/n/a.mkv"]));
            app.current_screen = screen;

            feed(
                &mut app,
                &events,
                snapshot_of_status(901, false, JobStatus::Done),
            );

            assert_eq!(app.current_screen, screen);
            assert!(!remote(&app).was_encoding);
        }
    }

    #[test]
    fn a_restarted_daemon_with_an_older_clock_is_applied() {
        let (mut app, _sent, events) = attached_app();
        feed(
            &mut app,
            &events,
            snapshot_with(90_000, false, &["/n/a.mkv"]),
        );
        let mut restarted = snapshot_with(5, false, &["/n/new.mkv", "/n/new2.mkv"]);
        restarted.instance = remote(&app).instance + 1;

        feed(&mut app, &events, restarted);

        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.queue.jobs[0].path, PathBuf::from("/n/new.mkv"));
        assert_eq!(remote(&app).last_taken_ms, 5);
        assert!(!app.daemon_blocked());
    }

    #[test]
    fn a_restart_ending_the_old_encode_does_not_open_finish() {
        let (mut app, _sent, events) = attached_app();
        feed(
            &mut app,
            &events,
            snapshot_with(90_000, true, &["/n/a.mkv"]),
        );
        app.navigate_to_queue();
        let mut restarted = snapshot_of_status(5, false, JobStatus::Done);
        restarted.instance = remote(&app).instance + 1;

        feed(&mut app, &events, restarted);

        assert_eq!(app.current_screen, Screen::Queue);
        assert!(!remote(&app).was_encoding);
    }

    #[test]
    fn a_restarted_daemon_of_another_version_is_blocked_with_a_message() {
        let (mut app, _sent, events) = attached_app();
        let mut restarted = snapshot_with(5, false, &["/n/other.mkv"]);
        restarted.instance = remote(&app).instance + 1;
        restarted.version = "0.0.1-old".into();

        feed(&mut app, &events, restarted);

        assert!(app.daemon_blocked());
        assert_eq!(remote(&app).version_mismatch.as_deref(), Some("0.0.1-old"));
        assert_eq!(
            app.message.as_deref(),
            Some(
                t(app.config.language, Msg::DaemonVersionMismatch)
                    .replace("{daemon}", "0.0.1-old")
                    .replace("{tui}", env!("CARGO_PKG_VERSION"))
                    .as_str()
            )
        );
        assert_eq!(app.queue.jobs[0].path, PathBuf::from("/nonexistent/a.mkv"));
    }

    #[test]
    fn a_rejected_token_shows_its_own_message_until_a_snapshot_arrives() {
        let (mut app, _sent, events) = attached_app();
        events.send(ClientEvent::TokenRejected).unwrap();
        app.process_client_events();

        let rejected = t(app.config.language, Msg::DaemonTokenRejected);
        assert!(app.daemon_blocked());
        assert!(remote(&app).reachable);
        assert_eq!(app.message.as_deref(), Some(rejected));

        feed(&mut app, &events, snapshot_with(900, false, &["/n/a.mkv"]));

        assert!(!app.daemon_blocked());
        assert!(app.message.is_none());
    }

    #[test]
    fn a_401_reply_blocks_with_the_token_message() {
        let (mut app, _sent, events) = attached_app();
        reply(
            &mut app,
            &events,
            RequestKind::Remove,
            Err(ClientError::Http {
                status: 401,
                error: "missing or invalid token".into(),
            }),
        );

        assert!(remote(&app).token_rejected);
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::DaemonTokenRejected))
        );
    }

    #[test]
    fn an_unreachable_preview_reply_ends_the_scan_with_an_error() {
        let (mut app, _sent, events) = attached_app();
        app.current_screen = Screen::FileExplorer;
        app.selection_mode = SelectionMode::FolderRecursive;
        app.scan_folder(Path::new("/srv/media"), true);
        assert!(app.folder_scan_active());

        reply(
            &mut app,
            &events,
            RequestKind::AddPreview,
            Err(ClientError::Unreachable("timed out".into())),
        );

        assert!(!app.folder_scan_active());
        assert_eq!(
            app.message.as_deref(),
            Some("The daemon did not answer: timed out")
        );
        assert_eq!(app.message_kind, MessageKind::Error);
    }

    #[test]
    fn analysis_ending_while_attached_opens_track_config() {
        let (mut app, _sent, events) = attached_app();
        app.navigate_to_queue();
        feed(
            &mut app,
            &events,
            snapshot_of_status(900, false, JobStatus::Analyzing),
        );

        feed(
            &mut app,
            &events,
            snapshot_of_status(901, false, JobStatus::AwaitingConfig),
        );

        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 0);
    }

    #[test]
    fn analysis_ending_on_settings_or_the_explorer_keeps_the_screen() {
        for screen in [Screen::Configuration, Screen::FileExplorer] {
            let (mut app, _sent, events) = attached_app();
            feed(
                &mut app,
                &events,
                snapshot_of_status(900, false, JobStatus::Analyzing),
            );
            app.current_screen = screen;

            feed(
                &mut app,
                &events,
                snapshot_of_status(901, false, JobStatus::AwaitingConfig),
            );

            assert_eq!(app.current_screen, screen);
        }
    }

    #[test]
    fn jobs_still_awaiting_config_do_not_reopen_track_config() {
        let (mut app, _sent, events) = attached_app();
        app.navigate_to_queue();
        feed(
            &mut app,
            &events,
            snapshot_of_status(900, false, JobStatus::Analyzing),
        );
        feed(
            &mut app,
            &events,
            snapshot_of_status(901, false, JobStatus::AwaitingConfig),
        );
        assert_eq!(app.current_screen, Screen::TrackConfig);
        app.navigate_to_queue();

        feed(
            &mut app,
            &events,
            snapshot_of_status(902, false, JobStatus::AwaitingConfig),
        );

        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn an_add_that_added_nothing_says_so() {
        for kind in [RequestKind::Add, RequestKind::AddFolder] {
            let (mut app, _sent, events) = attached_app();
            app.clear_message();
            reply(
                &mut app,
                &events,
                kind,
                Ok(json!({"added": 0, "already_queued": 2})),
            );
            assert_eq!(
                app.message.as_deref(),
                Some(t(app.config.language, Msg::NothingAdded))
            );

            let (mut app, _sent, events) = attached_app();
            app.clear_message();
            reply(
                &mut app,
                &events,
                kind,
                Ok(json!({"added": 1, "already_queued": 0})),
            );
            assert!(app.message.is_none());
        }
    }

    #[test]
    fn new_conversion_while_attached_clears_finished_and_goes_home() {
        let (mut app, sent, _events) = attached_app();
        app.queue.jobs[0].status = JobStatus::Done;
        app.current_screen = Screen::Finish;

        app.new_conversion();

        assert_eq!(app.current_screen, Screen::Home);
        assert!(app.confirm_dialog.is_none());
        assert_eq!(
            sent_requests(&sent),
            vec![ClientRequest::ClearFinished(json!({"confirm": false}))]
        );
        assert_eq!(app.queue.jobs.len(), 2);
    }

    #[test]
    fn new_conversion_while_attached_with_a_finished_rip_asks_first() {
        let (mut app, sent, _events) = attached_app();
        app.queue.jobs[0].status = JobStatus::Done;
        app.queue.jobs[0].temporary = true;
        app.current_screen = Screen::Finish;

        app.new_conversion();

        assert_eq!(app.current_screen, Screen::Home);
        assert_eq!(
            app.confirm_dialog,
            Some((ConfirmAction::ClearFinishedRips, false))
        );
        assert_eq!(sent_requests(&sent), vec![]);
        assert_eq!(app.queue.jobs.len(), 2);
    }
}
