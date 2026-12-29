use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Navigate",
        Msg::MoveUp => "Move up",
        Msg::Select => "Select",
        Msg::Proceed => "Proceed",
        Msg::Back => "Back",
        Msg::Toggle => "Toggle",
        Msg::Quit => "Quit",
        Msg::Continue => "Continue",
        Msg::Cancel => "Cancel",
        Msg::Confirm => "Confirm",
        Msg::NewConversion => "New conversion",
        Msg::Adjust => "Adjust",
        Msg::EditText => "Edit text",
        Msg::Save => "Save",
        Msg::SwitchPanel => "Switch panel",
        Msg::SwitchMode => "Switch mode",
        Msg::AllAudio => "All audio",
        Msg::AllSubs => "All subs",
        Msg::CopyTracks => "Copy",
        Msg::ToOpus => "To Opus",
        Msg::AllOpus => "All to Opus",
        Msg::AddToQueue => "Add to queue",
        Msg::AlreadyOpus => "already Opus",
        Msg::SubtitleNotIncluded => "not included: unsupported by the container",
        Msg::OpusUnavailable => "libopus missing",
        Msg::AudioMode => "Audio tracks",
        Msg::OpusBitratePerChannel => "Opus kbps per channel",
        Msg::SkipAlreadyOpus => "Skip tracks already in Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Open folder",
        Msg::SelectThisFolder => "Select this folder",
        Msg::SelectCurrentFolder => "Select current folder",
        Msg::SwitchFile => "Switch file",
        Msg::Cancelling => "Cancelling…",
        Msg::MenuTitle => "Menu",
        Msg::AppTitle => "AV1 Video Converter",
        Msg::Connected => "Connected",
        Msg::Disconnected => "Disconnected",
        Msg::QueueEmpty => "Queue is empty",
        Msg::SelectedFile => "Selected file",
        Msg::Session => "Session",
        Msg::DiscActivity => "Disc operation in progress",
        Msg::VerificationFailed => "Verification failed",
        Msg::HomeOpenFile => "Open video file",
        Msg::HomeOpenFolderRecursive => "Open folder (recursive)",
        Msg::HomeRipDisc => "Rip DVD / Blu-ray",
        Msg::DiscSelectDrive => "Select Drive",
        Msg::DiscSelectTitles => "Select Titles",
        Msg::DiscNothingSelected => "Mark a title with Space before ripping.",
        Msg::DiscOpenFolder => "Open a disc folder…",
        Msg::DiscSelectFolder => "Select Disc Folder",
        Msg::DiscScanThisFolder => "Scan this disc",
        Msg::DiscScanThisImage => "Scan disc image",
        Msg::DiscScanning => "Scanning disc…",
        Msg::DiscDiscovering => "Discovering optical drives…",
        Msg::DiscNoTitles => "No titles found on this disc",
        Msg::DiscRipAction => "Rip",
        Msg::DiscChapterCount => "{n} chapters",
        Msg::StatusRipping => "Ripping",
        Msg::DiscNotInstalled => {
            "MakeMKV was not found. Install it from makemkv.com, or set makemkvcon_path under [disc] in config.toml."
        }
        Msg::DiscNoDrive => "No optical drive was found",
        Msg::DiscDriveEmpty => "The drive is empty. Insert a disc and try again.",
        Msg::DiscPermissionDenied => {
            "The drive could not be opened: permission denied. On Linux, add your user to the 'cdrom' group."
        }
        Msg::DiscKeyExpired => {
            "MakeMKV's Blu-ray key has expired. Refresh it in MakeMKV; this is not a fault of this tool. DVDs are unaffected."
        }
        Msg::DiscUnreadable => {
            "The disc could not be read. It may be damaged, unsupported, or have been ejected."
        }
        Msg::DiscInsufficientSpace => {
            "Not enough free space in the staging directory for this title"
        }
        Msg::DiscChanged => "The disc in the drive is not the one that was scanned. Scan it again.",
        Msg::DiscNoDestination => {
            "Set an output directory in Settings before ripping: the encode cannot be written to the staging directory."
        }
        Msg::DiscNotADiscFolder => {
            "That is not a ripped disc: pick a folder holding VIDEO_TS or BDMV, or an ISO image."
        }
        Msg::DiscFailedPrefix => "MakeMKV reported",
        Msg::Configuration => "Configuration",
        Msg::EncoderLabel => "Encoder",
        Msg::VmafDisabled => "VMAF quality validation disabled",
        Msg::VmafEnabledOpen => "VMAF quality validation enabled (threshold: ",
        Msg::DepsNotAvailable => "Required dependencies not available",
        Msg::CurrentDirectory => "Current Directory",
        Msg::SelectVideoFile => "Select Video File",
        Msg::SelectFolder => "Select Folder",
        Msg::SelectedCount => "{n} selected",
        Msg::NoVideoFiles => "No video files found in this folder",
        Msg::ScanningFiles => "Scanning files…",
        Msg::ConfirmSelection => "Confirm Selection",
        Msg::Files => "Files",
        Msg::FilesSelectedCount => "{n} files selected",
        Msg::FileLabel => "File",
        Msg::ResolutionLabel => "Resolution",
        Msg::TypeLabel => "Type",
        Msg::ModeLabel => "Mode",
        Msg::OutputFileLabel => "Output File",
        Msg::RemuxOnly => "Remux Only (Copy Video)",
        Msg::EncodeVideo => "Encode Video (AV1)",
        Msg::VideoInfo => "Video Info",
        Msg::ScrollDetails => "Scroll details",
        Msg::DiscOperationRunning => "A disc operation is already running",
        Msg::DetectingEncoder => "Detecting the AV1 encoder…",
        Msg::AudioTracks => "Audio Tracks",
        Msg::SubtitleTracks => "Subtitle Tracks",
        Msg::SpaceToToggle => "Space to toggle",
        Msg::ForcedTag => "Forced",
        Msg::Unknown => "Unknown",
        Msg::DvDialogTitle => "Dolby Vision Source",
        Msg::DvDialogPrompt => "This file contains Dolby Vision. How should it be converted?",
        Msg::DvOptionKeep => "AV1 with Dolby Vision (profile 10)",
        Msg::DvOptionKeepDesc => "Keeps the dynamic metadata in the AV1 stream",
        Msg::DvOptionHdr10 => "AV1 with true HDR10",
        Msg::DvOptionHdr10Desc => "Drops the DV layer, keeps HDR10 static metadata",
        Msg::DvP5Warning => {
            "Profile 5 has no HDR10 base layer: keeping DV needs a DV-capable player; HDR10 tone-maps on the GPU (Vulkan)."
        }
        Msg::DvRecommended => "recommended",
        Msg::DvRequiresSvt => "Dolby Vision passthrough requires the SVT-AV1 encoder",
        Msg::DvModeHelp => "DV Mode",
        Msg::DvKeptTag => "kept",
        Msg::DvConvertedTag => "to HDR10",
        Msg::UseRecommended => "Use recommended",
        Msg::AnalyzingFilesTitle => "Analyzing Files...",
        Msg::Encoding => "Encoding",
        Msg::ConversionQueue => "Conversion Queue",
        Msg::Waiting => "Waiting...",
        Msg::Complete => "Complete!",
        Msg::StatusAnalyzing => "Analyzing...",
        Msg::StatusConfiguring => "Awaiting tracks",
        Msg::StatusReady => "Ready",
        Msg::StatusVerifying => "Verifying quality...",
        Msg::StatusSearching => "Finding CRF...",
        Msg::StatusDone => "Done",
        Msg::Elapsed => "Elapsed",
        Msg::Eta => "ETA",
        Msg::Cancelled => "Cancelled",
        Msg::Error => "Error",
        Msg::ConversionComplete => "Conversion Complete!",
        Msg::Success => "Success",
        Msg::QualityWarning => "Quality Warning",
        Msg::SourceLabel => "Source",
        Msg::OutputLabel | Msg::GroupOutput => "Output",
        Msg::ReductionLabel => "Reduction",
        Msg::SizeIncrease => "Size increase",
        Msg::SourceFileDeleted => "Source file deleted",
        Msg::SourceKept => "Source kept",
        Msg::KeepDvConverted => "Dolby Vision was converted to HDR10",
        Msg::KeepAudioTranscoded => "audio was transcoded and VMAF does not verify it",
        Msg::KeepSubtitleChanged => "a selected subtitle track was converted or left out",
        Msg::KeepDvProfile7 => "the Dolby Vision profile 7 enhancement layer is not carried over",
        Msg::KeepChromaOrBitDepth => {
            "chroma or bit depth may be reduced by the 4:2:0 10-bit encode"
        }
        Msg::KeepStreamsUnchecked => "the source streams could not be checked",
        Msg::KeepExtraStreams => "the source has video or data streams the output does not carry",
        Msg::KeepAttachments => "cover art or attachments are not carried into the output",
        Msg::KeepCancelled => "cancellation was requested",
        Msg::KeepOutputChanged => "the encoded output changed before deletion",
        Msg::KeepFlushFailed => "the encoded output could not be flushed to disk",
        Msg::KeepSymlink => "the source is a symbolic link",
        Msg::KeepSourceChanged => "the source changed while the job was running",
        Msg::KeepDeleteFailed => "deleting the source failed",
        Msg::KeepLedgerUnwritable => "the deletion record could not be written",
        Msg::KeepPictureProcessed => "the output was cropped or deinterlaced",
        Msg::KeepHdr10PlusDropped => "its HDR10+ dynamic metadata is not carried into the output",
        Msg::TimeLabel => "Time",
        Msg::ResultTitle => "Result",
        Msg::Summary => "Summary",
        Msg::Results => "Results",
        Msg::Converted => "Converted",
        Msg::Skipped => "Skipped",
        Msg::Errors => "Errors",
        Msg::TotalSpaceSaved => "Total space saved",
        Msg::TotalSpaceIncreased => "Total size increase",
        Msg::TotalTime => "Total time",
        Msg::ThresholdLabel => "threshold",
        Msg::SourceDeletedTag => "source deleted",
        Msg::SourceKeptTag => "source kept",
        Msg::QualExcellent => "Excellent",
        Msg::QualVeryGood => "Very Good",
        Msg::QualGood => "Good",
        Msg::QualFair => "Fair",
        Msg::QualPoor => "Poor",
        Msg::QualBad => "Bad",
        Msg::CancelEncodingTitle => "Cancel Encoding",
        Msg::CancelEncodingPrompt => {
            "Cancel the current encoding? Jobs waiting to encode are cancelled too."
        }
        Msg::CancelDiscTitle => "Cancel Disc Operation",
        Msg::CancelDiscPrompt => "Cancel the current disc scan or rip?",
        Msg::ExitAppTitle => "Exit Application",
        Msg::ExitAppPrompt => {
            "Files or track choices you have not confirmed will be lost. Exit anyway?"
        }
        Msg::ExitAppUnsavedPrompt => "Unsaved settings will be lost. Exit anyway?",
        Msg::DiscardConfigTitle => "Discard Changes",
        Msg::DiscardConfigPrompt => "You have unsaved changes. Discard them and return home?",
        Msg::CancelAnalysisTitle => "Cancel Analysis",
        Msg::CancelAnalysisPrompt => "Cancel the remaining file analysis?",
        Msg::FinishResetPrompt => "Clear the queue and return to the home screen?",
        Msg::Yes => "Yes",
        Msg::No => "No",
        Msg::Settings => "Settings",
        Msg::SavedExclaim => "Saved!",
        Msg::UnsavedChanges => "Unsaved changes",
        Msg::InvalidAddress => "Enter a valid IP address",
        Msg::InvalidPort => "Enter a port from 1 to 65535",
        Msg::InvalidContainer => "Container must be mkv, mp4 or webm",
        Msg::InvalidAuthToken => "Access token must use printable ASCII characters and no spaces",
        Msg::OutputDirectoryMissing => {
            "Saved, but the output directory does not exist: encodes and disc rips that write there will fail until it is created or changed"
        }
        Msg::OutputDirectoryInvalid => "Output directory must be an existing directory",
        Msg::BrowseRootRequired => {
            "A daemon browse root (daemon.browse_root) is required when binding outside loopback"
        }
        Msg::QueueUnreadable => {
            "The saved queue could not be read; its contents were kept in {path}"
        }
        Msg::BrowseRootInvalid => "Daemon browse root must be an existing directory",
        Msg::StagingDirectoryInvalid => "Disc staging directory must be an existing directory",
        Msg::MakemkvconInvalid => {
            "MakeMKV path must be an existing file named makemkvcon or makemkvcon64"
        }
        Msg::TokenTooShort => "Access token must contain at least 32 characters",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "Output directory must be an existing directory inside the daemon browse root"
        }
        Msg::SettingsRestoreFailed => {
            "The settings were refused, but config.toml still holds them: the previous settings could not be written back"
        }
        Msg::BrowseRootExcludesJobs => "The new browse root leaves out one or more queued jobs",
        Msg::QueuedRipsNeedOutputDirectory => "Queued disc rips need an output directory",
        Msg::QueuedRipsPinStagingDirectory => {
            "Queued disc rips are stored in the current staging directory"
        }
        Msg::ThresholdTooLowToDelete => {
            "A VMAF threshold of 0 proves nothing; raise it or turn off deleting the source"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Tracks",
        Msg::CfgGroupDisc => "Disc",
        Msg::CfgVmafThreshold => "VMAF Threshold",
        Msg::CfgVmafEnabled => "VMAF Enabled",
        Msg::CfgDeleteSource => "Delete Source if VMAF Passes",
        Msg::CfgCrfMode => "CRF Selection",
        Msg::CrfModeFixed => "Fixed",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automatic",
        Msg::CrfModeHint => {
            "Automatic encodes short samples at several CRF values and keeps the highest one that meets the VMAF threshold. A full encode that still misses it is redone once at a lower CRF."
        }
        Msg::CfgSvtPreset => "SVT-AV1 Preset",
        Msg::CfgNvencPreset => "NVENC Preset",
        Msg::CfgQualityPreset => "Quality Preset",
        Msg::QpLow => "Low",
        Msg::QpMedium => "Medium",
        Msg::QpHigh => "High",
        Msg::QpCustom => "Custom",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Film Grain",
        Msg::CfgQsvQuality => "QSV Quality",
        Msg::CfgAmfQuality => "AMF Quality",
        Msg::EncoderSvtAv1 => "SVT-AV1 (software)",
        Msg::VmafMinScore => "(min {score})",
        Msg::CfgOutputSuffix => "Output Suffix",
        Msg::CfgOutputContainer => "Output Container",
        Msg::CfgSameDirectory => "Same Directory Output",
        Msg::CfgAudioLanguages => "Preferred Audio Languages",
        Msg::CfgSubtitleLanguages => "Preferred Subtitle Languages",
        Msg::CfgLanguage => "Language",
        Msg::GroupAppearance => "Appearance",
        Msg::CfgTheme => "Theme",
        Msg::ThemePreview => "Theme preview",
        Msg::ThemeHint => {
            "←/→ previews the theme. Save applies it to your account, not the daemon."
        }
        Msg::CfgIcons => "Icons",
        Msg::CfgBorders => "Borders",
        Msg::CfgMotion => "Animate activity",
        Msg::BordersRounded => "Rounded",
        Msg::BordersPlain => "Plain",
        Msg::IconsHint => {
            "Nerd Font needs a patched font in this terminal. ASCII also simplifies borders and punctuation."
        }
        Msg::MotionHint => {
            "Animates work that has no percentage, such as analysis and verification."
        }
        Msg::AppearanceLoadFailed => "Cannot load appearance.toml. Using the default appearance.",
        Msg::AppearanceSaveFailed => {
            "Could not save appearance.toml. No settings sent to the daemon: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Appearance saved locally. Daemon settings not confirmed: {error}"
        }
        Msg::SettingsSavePending => {
            "Waiting for the previous save. Try again after the daemon replies."
        }
        Msg::CfgDaemonAutostart => "Run at Startup",
        Msg::CfgDaemonAutostartHint => {
            "Start the daemon at login to resume queued work without opening the TUI. Applies immediately, without saving."
        }
        Msg::CfgDaemonBindAddress => "Daemon Bind Address",
        Msg::CfgDaemonPort => "Daemon Port",
        Msg::CfgDaemonBrowseRoot => "Daemon Browse Root",
        Msg::CfgMakemkvconPath => "MakeMKV Executable",
        Msg::CfgStagingDirectory => "Disc Staging Directory",
        Msg::CfgCrop => "Crop black bars",
        Msg::CfgDeinterlace => "Deinterlace",
        Msg::CfgInverseTelecine => "Inverse telecine",
        Msg::CfgDiscRipsOnly => "Crop/deinterlace disc rips only",
        Msg::CfgDeleteProcessedSource => "Delete cropped/deinterlaced sources",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF compares against the source cropped or deinterlaced the same way: it cannot show that the crop or deinterlace itself was right."
        }
        Msg::CfgDeleteHdr10PlusSource => "Delete HDR10+ sources",
        Msg::DeleteHdr10PlusSourceWarning => {
            "The AV1 output does not carry the HDR10+ dynamic metadata. Deleting the source loses it for good."
        }
        Msg::Hdr10PlusDroppedHint => "HDR10+ dynamic metadata is not carried into the output.",
        Msg::InverseTelecineHint => {
            "Telecined film (NTSC DVD) is restored to its original frames instead of deinterlaced. Needs Deinterlace."
        }
        Msg::CfgDaemonAuthToken => "Daemon Access Token",
        Msg::CfgDaemonAllowInsecureLan => "Allow insecure LAN bind (plain HTTP)",
        Msg::CfgDaemonBehindProxy => "Behind a reverse proxy",
        Msg::DaemonLegacyConsent => {
            "The daemon was disabled. Starting it may resume saved conversions. Run `av1converter --start` once to continue."
        }
        Msg::DaemonManualLan => {
            "Automatic startup requires a loopback address. Run `av1converter --start` to listen on the network."
        }
        Msg::DaemonListening => "Daemon listening on",
        Msg::DaemonPublicHttp => {
            "Warning: this network-facing daemon uses plain HTTP. Put it behind HTTPS or use it only on a trusted network."
        }
        Msg::DaemonPublicHttpRefused => {
            "Refusing a non-loopback bind over plain HTTP. Set daemon.allow_insecure_lan = true to opt in, or bind to 127.0.0.1 and use an HTTPS reverse proxy."
        }
        Msg::DaemonTokenGenerated => {
            "No strong access token was set, so one has been generated and saved to the config. The daemon reads it from there."
        }
        Msg::EncoderUnavailable => {
            "Warning: the selected encoder is missing from this FFmpeg build; every encode will fail."
        }
        Msg::ConfigUnreadableRefused => {
            "config.toml could not be read; fix or remove it and try again"
        }
        Msg::DaemonShuttingDown => "Shutting down, stopping current encode...",
        Msg::DaemonStarted => "Daemon started in the background",
        Msg::DaemonStartFailed => "Daemon failed to start; see the log at",
        Msg::DaemonAlreadyRunning => "Daemon is already running",
        Msg::DaemonRefusedTuiEncoding => {
            "A TUI (pid {pid}) is encoding. Finish or quit it before starting the daemon."
        }
        Msg::DaemonRunning => "Daemon is running",
        Msg::DaemonNotRunning => "Daemon is not running",
        Msg::DaemonStopped => "Daemon stopped",
        Msg::DaemonStopFailed => "Failed to stop the daemon:",
        Msg::DaemonStopHint => "Stop it with: av1converter --stop",
        Msg::DaemonServiceInstalled => "Daemon will start at login",
        Msg::DaemonServiceStillStarting => {
            "The daemon is still starting; run av1converter --status in a moment to check it."
        }
        Msg::DaemonServiceUninstalled => "Daemon will no longer start at login",
        Msg::DaemonServiceFailed => "Could not update login autostart:",
        Msg::DaemonServiceUnsupported => {
            "Starting at login is only supported on Linux (systemd) and macOS"
        }
        Msg::DaemonServiceLingerHint => "On a headless machine, run: loginctl enable-linger $USER",
        Msg::DaemonAutostartOn => "Starts at login",
        Msg::DaemonAutostartOff => "Does not start at login",
        Msg::ClearFinished => "Clear finished",
        Msg::SelectFolderRecursive => "Select a folder (recursive)",
        Msg::TracksLocked => "This job is already encoding — tracks cannot be changed.",
        Msg::ApplyRemaining => "Apply to remaining files",
        Msg::TracksApplied => "Applied to {n} files",
        Msg::SelectAll => "Select all",
        Msg::ClearAll => "Clear all",
        Msg::RemovedFinished => "Removed {n} finished job(s)",
        Msg::NothingAdded => "Nothing was added",
        Msg::RemoveFromQueue => "Remove from queue",
        Msg::GroupGeneral => "General",
        Msg::GroupQuality => "Quality",
        Msg::GroupPerformance => "Performance",
        Msg::GroupAudio => "Audio",
        Msg::GroupDaemon => "Daemon",
        Msg::GroupVideo => "Picture",
        Msg::PictureCropped => "cropped to {width}×{height}",
        Msg::PictureDeinterlaced => "deinterlaced",
        Msg::PictureInverseTelecined => "inverse telecined",
        Msg::GroupRateFactors => "Rate factors",
        Msg::CfgOutputDirectory => "Output directory",
        Msg::CfgSelectAllFallback => "Select all tracks as fallback",
        Msg::CfgAudioModeOpus => "Convert to Opus",
        Msg::RestartRequired => "Requires a daemon restart.",
        Msg::DeleteSourceWarning => {
            "Permanent: after video quality passes, the source is deleted. Audio, subtitles and metadata are not quality-checked."
        }
        Msg::BackToQueue => "Back to queue",
        Msg::ConfirmTracks => "Confirm tracks",
        Msg::ErrOutsideBrowseRoot => "That path is outside the configured browse root.",
        Msg::ErrPathMissing => "That path does not exist.",
        Msg::ErrNotVideoFile => "That file is not a video file.",
        Msg::ErrNotDirectory => "That path is not a folder.",
        Msg::ErrReadDirectory => "The folder cannot be read: {error}",
        Msg::ErrJobEncoding => "That file is already encoding.",
        Msg::ErrJobNotEditable => "That file is encoding or already finished.",
        Msg::ErrTargetChanged => {
            "The output codec in Settings changed. Check this file again before encoding."
        }
        Msg::ErrJobRipping => "That file is being ripped from the disc.",
        Msg::ErrExperimentalSource => {
            "H.266 cannot take disc titles, remuxes or this type of Dolby Vision. Choose an AV1 encoder in Settings for this file."
        }
        Msg::ErrExperimentalDisc => {
            "Disc titles can only be encoded to AV1. Finish or remove them before choosing an experimental codec, or choose an AV1 encoder to rip."
        }
        Msg::ErrCodecChecking => {
            "Still checking whether FFmpeg can write {codec} in {container}. Try again in a moment."
        }
        Msg::ErrCodecUnavailable => {
            "The daemon's FFmpeg cannot write a working {codec} file in {container}. Install a build that can and restart the daemon, or choose another format."
        }
        Msg::EncoderSvtAv2 => "AV2 (Experimental)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · SDR only. Playback support varies. Original kept. Requires a compatible patched FFmpeg build."
        }
        Msg::Av2Notice => {
            "AV2 (Experimental) · MP4 · SDR only. Playback support varies. Original kept."
        }
        Msg::ErrAv2Source => "AV2 requires an SDR file without remuxing or disc staging.",
        Msg::ErrAv2Movie => "AV2 MP4 validation failed. Original kept.",
        Msg::EncoderVvenc => "H.266 / VVC (experimental)",
        Msg::CfgVvcPreset => "VVC preset",
        Msg::CfgVvcQp => "VVC QP",
        Msg::DescVvenc => {
            "Much slower than AV1 and only sometimes smaller. Never deletes the source."
        }
        Msg::DescVvcPreset => "0 is fastest; 4 is slowest and compresses best. Default: 2.",
        Msg::DescVvcQp => {
            "Fixed quality from 0 to 63. Lower is better quality and a larger file. Default: 24."
        }
        Msg::ProbeChecking => "The daemon is checking what its FFmpeg can write.",
        Msg::ProbeMissingEncoder => "The daemon's FFmpeg does not include this encoder.",
        Msg::ProbeDecodeFailed => {
            "The daemon's FFmpeg cannot decode this format, so the output could not be checked."
        }
        Msg::ProbeFailed => "A test encode in this container failed on the daemon.",
        Msg::VvcNotice => {
            "Experimental H.266 / VVC encode: slow, and few players support it. The source is always kept."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 cannot keep Dolby Vision. The output uses the standard picture stored in this file."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 cannot keep Dolby Vision. This profile 5 file is converted to HDR10 on the GPU and is not checked with VMAF."
        }
        Msg::ErrScanRunning => "Another recursive folder scan is already running.",
        Msg::ErrScanDiscFirst => "Scan the disc before ripping from it.",
        Msg::ErrAutostartLocalOnly => {
            "Autostart can only be changed from the machine running the daemon."
        }
        Msg::ErrIo => "I/O error during '{operation}' on '{path}': {message}",
        Msg::ErrAnalysisFailed => "Video analysis failed: {message}",
        Msg::ErrConfigFailed => "Configuration error: {message}",
        Msg::ErrVmafFailed => "VMAF calculation failed: {message}",
        Msg::ErrParseFailed => "Parse error in {context}: {message}",
        Msg::ErrCommandFailed => "Command execution failed: {message}",
        Msg::ErrAnalysisPanicked => "Analysis crashed on {path}",
        Msg::ErrNoVideoStream => "The file has no video stream",
        Msg::ErrMissingDecoder => {
            "This FFmpeg cannot decode {codec}. Install a full FFmpeg build, then add the file again"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "The source changed since it was analysed; remove it and add it again"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "The source changed while the job was being prepared; remove it and add it again"
        }
        Msg::ErrSourceHoldFailed => "The source file could not be held open: {error}",
        Msg::ErrOutputIsInput => {
            "The output path is the same as the input file; check the output suffix and container"
        }
        Msg::ErrOutputExists => "The output file already exists and will not be overwritten",
        Msg::ErrOutputAppeared => {
            "The output file appeared while encoding and will not be overwritten"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg stopped {missing}s short of the source's {duration}s and still reported success"
        }
        Msg::ErrFfmpegFailed => "FFmpeg failed ({status})",
        Msg::ErrPathNotUtf8 => "The file path is not valid UTF-8: {path}",
        Msg::ErrEncodePanicked => "Encoding crashed on {path}",
        Msg::Browse => "Browse…",
        Msg::RemoveRipPrompt => "Remove this job? Its ripped disc file will be deleted.",
        Msg::ClearFinishedRipPrompt => {
            "Clear finished jobs? Ripped disc files among them will be deleted."
        }
        Msg::TerminalTooSmall => {
            "Terminal too small. Resize to at least {w} × {h}. Press q to quit."
        }
        Msg::DaemonVersionMismatch => {
            "The running daemon is version {daemon}, this TUI is {tui}. Run `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "The daemon is running but not answering on {addr}.",
        Msg::DaemonUnreachableRetrying => "Daemon unreachable, retrying…",
        Msg::DaemonTokenRejected => {
            "The daemon rejected this TUI's access token. Check `daemon.auth_token` in config.toml."
        }
        Msg::JobRemovedByDaemon => "This job is no longer in the daemon's queue.",
        Msg::TracksNotConfirmed => {
            "Track changes not applied yet. Open the file again and press Enter to apply them."
        }
        Msg::NoAudioSelected => "No audio selected: the output will be silent.",
        Msg::DaemonRestartedEditDiscarded => {
            "The daemon restarted; the track selection was discarded."
        }
        Msg::DaemonRequestFailed => "The daemon did not answer: {error}",
        Msg::HostSettingsReadOnly => {
            "Host settings are read-only: the daemon sees this TUI as a remote client."
        }
        Msg::DepsTitle => "Dependencies",
        Msg::DepFfmpeg => "FFmpeg & FFprobe (8.0+)",
        Msg::DepHevc => "HEVC (H.265) decoder",
        Msg::DepH264 => "H.264 decoder",
        Msg::DepVc1 => "VC-1 decoder",
        Msg::DepSvtAv1 => "SVT-AV1 encoder",
        Msg::DepVmaf => "VMAF verification",
        Msg::DepOpus => "Opus audio transcoding",
        Msg::DepLibplacebo => "libplacebo (DV profile 5 tone-mapping)",
        Msg::DepMakemkv => "MakeMKV (disc ripping)",
        Msg::DepInstalled => "Installed",
        Msg::DepMissing => "Missing",
        Msg::DepCopyCommand => "Copy command",
        Msg::DepCopied => "Command copied to the clipboard",
        Msg::DepNoCommand => "No one-line install on this platform — see the documentation",
        Msg::Retry => "Retry",
        Msg::RetryAll => "Retry all",
        Msg::RetryRefused => "{n} file(s) could not be retried",
        Msg::ErrJobNotEncoding => "This file is not being encoded.",
        Msg::SkipFile => "Skip current file",
        Msg::SkipFilePrompt => "Stop encoding {file}? The other files continue.",
        Msg::CopyPath => "Copy output path",
        Msg::PathCopied => "Output path copied",
        Msg::FinishedWithErrors => "Finished with errors",
        Msg::ApplyRemainingPrompt => {
            "Use these choices for this file and {n} more, and queue them for encoding? Tracks are matched by position."
        }
        Msg::ApplyRemainingDiffers => "Files with different tracks: {m}. Check them first.",
        Msg::ValueNone => "None",
        Msg::DescRateFactorAuto => {
            "Where automatic CRF starts searching for the highest value that meets the VMAF threshold."
        }
        Msg::ValueNotSet => "Not set",
        Msg::ValueUnrestricted => "Unrestricted",
        Msg::ValueSystemTemp => "System temp folder",
        Msg::ValueAllTracks => "All tracks",
        Msg::DescLanguage => "Language of the interface and daemon messages.",
        Msg::DescEncoder => {
            "SVT-AV1 runs on the CPU. The others need a supported NVIDIA, Intel or AMD GPU."
        }
        Msg::DescBorders => "Corner style of panels and dialogs.",
        Msg::DescSvtPreset => "0 is slowest and compresses best; 13 is fastest. Default: 4.",
        Msg::DescNvencPreset => {
            "p1 is fastest; p7 is slowest and gives the best quality. Default: p4."
        }
        Msg::DescQualityPreset => {
            "Higher quality makes larger files. Custom lets you set each resolution yourself."
        }
        Msg::DescVmafEnabled => {
            "Compare each output with its source after encoding. Needed for automatic CRF and source deletion."
        }
        Msg::DescVmafThreshold => {
            "Minimum score, from 0 to 100, for both the average and the worst sampled frame. Default: 90."
        }
        Msg::DescRateFactor => "Lower values give better quality and larger files.",
        Msg::DescFilmGrain => "Strength of recreated film grain, from 0 (off) to 50.",
        Msg::DescOutputSuffix => "Added to the end of output filenames.",
        Msg::DescOutputContainer => "File format of new outputs.",
        Msg::DescSameDirectory => {
            "Save each output next to its source. When off, use the output directory."
        }
        Msg::DescOutputDirectory => {
            "Existing folder for outputs when they are not saved next to the source. Disc rips always use it."
        }
        Msg::DescTrackLanguages => {
            "Language codes separated by commas, for example eng, ita. Matching tracks are selected."
        }
        Msg::DescSelectAllFallback => {
            "When no track matches, select them all. When off, keep the first audio track and no subtitles."
        }
        Msg::DescAudioMode => "What new files start with. You can change it for each track.",
        Msg::DescOpusBitrate => "Stereo uses twice this value and 5.1 six times. Default: 64.",
        Msg::DescSkipOpus => "Copy Opus tracks instead of encoding them again.",
        Msg::DescCrop => "Detect black bars and remove them.",
        Msg::DescDeinterlace => {
            "Detect interlaced video, common on DVDs, and convert it to full frames."
        }
        Msg::DescDiscRipsOnly => "Leave files you add yourself uncropped and interlaced.",
        Msg::DescBindAddress => {
            "Address the daemon listens on. 127.0.0.1 allows only this computer."
        }
        Msg::DescPort => "Port the daemon listens on. Default: 8399.",
        Msg::DescBrowseRoot => {
            "Only files in this folder can be browsed or converted. Required for network access."
        }
        Msg::DescAccessToken => {
            "Password clients use to connect to the daemon. Created automatically. Leave blank to keep the current one."
        }
        Msg::InsecureLanWarning => {
            "When on with a network bind address, other devices can reach the daemon and the access token travels unencrypted."
        }
        Msg::DescBehindProxy => {
            "Turn on when a reverse proxy on this computer forwards to the daemon. Every client then counts as remote, so the Daemon and Disc settings become read-only here too. To turn it off, stop the daemon and edit config.toml."
        }
        Msg::DescMakemkvconPath => "Location of makemkvcon. Leave blank to find it automatically.",
        Msg::DescStagingDirectory => "Where ripped titles wait to be encoded.",
        Msg::EditValue => "Type value",
        Msg::InvalidNumber => "Enter a number from {min} to {max}",
        Msg::InvalidWholeNumber => "Enter a whole number from {min} to {max}",
        Msg::NextSection => "Next section",
        Msg::PreviousSection => "Previous section",
        Msg::ShowHidden => "Show hidden",
        Msg::HideHidden => "Hide hidden",
        Msg::Search => "Search",
        Msg::RemoveFromList => "Remove from list",
        Msg::WorkContinues => {
            "Work continues in the background. Run av1converter to see it, or av1converter --stop to stop it."
        }
        Msg::FinishingRequests => {
            "Waiting for the daemon to accept your last changes. Press Ctrl+C to stop waiting."
        }
        Msg::ExitAppAllPrompt => {
            "Unsaved settings and files or track choices you have not confirmed will be lost. Exit anyway?"
        }
        Msg::Help => "Help",
        Msg::HelpShiftNote => "Capital letters need Shift.",
        Msg::FirstLast => "First / last",
        Msg::TenRows => "Move 10 rows",
    }
}
