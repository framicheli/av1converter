//! Lightweight, dependency-free internationalization.
//!
//! Every user-facing string maps to a [`Msg`] key. [`t`] resolves a key for the
//! active [`Language`] to a `&'static str`. English is the default and the
//! fallback intent for every key. The match in [`t`] is exhaustive over `Msg`;
//! every key resolves in every language.

use serde::{Deserialize, Serialize};

/// UI language. Stored in the config file and selectable in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "zh")]
    Chinese,
}

impl Language {
    /// All languages, in display/cycle order.
    pub const ALL: [Language; 6] = [
        Language::English,
        Language::Italian,
        Language::Spanish,
        Language::French,
        Language::German,
        Language::Chinese,
    ];

    /// Native name shown in the language selector.
    pub fn display_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Italian => "Italiano",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::German => "Deutsch",
            Language::Chinese => "中文",
        }
    }

    pub fn cycle(self, forward: bool) -> Self {
        crate::utils::cycle(&Self::ALL, self as usize, forward)
    }
}

/// A translatable message key. Each maps to one string per [`Language`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    // ── Shared help / action words ───────────────────────────────────────────
    Navigate,
    MoveUp,
    Select,
    Proceed,
    Back,
    Toggle,
    Quit,
    Continue,
    Cancel,
    Confirm,
    NewConversion,
    Adjust,
    EditText,
    Save,
    SwitchPanel,
    SwitchMode,
    AllAudio,
    AllSubs,
    CopyTracks,
    ToOpus,
    AllOpus,
    AddToQueue,
    AlreadyOpus,
    SubtitleNotIncluded,
    OpusUnavailable,
    AudioMode,
    OpusBitratePerChannel,
    SkipAlreadyOpus,
    OpenFolderAction,
    SelectThisFolder,
    SelectCurrentFolder,
    SwitchFile,
    Cancelling,

    // ── Home ─────────────────────────────────────────────────────────────────
    MenuTitle,
    AppTitle,
    Connected,
    Disconnected,
    QueueEmpty,
    SelectedFile,
    Session,
    DiscActivity,
    VerificationFailed,
    HomeOpenFile,
    HomeOpenFolder,
    HomeOpenFolderRecursive,
    HomeRipDisc,
    DiscSelectDrive,
    DiscSelectTitles,
    DiscNothingSelected,
    DiscOpenFolder,
    DiscSelectFolder,
    DiscScanThisFolder,
    DiscScanThisImage,
    DiscScanning,
    DiscDiscovering,
    DiscNoTitles,
    DiscRipAction,
    DiscChapterCount,
    StatusRipping,
    DiscNotInstalled,
    DiscNoDrive,
    DiscDriveEmpty,
    DiscPermissionDenied,
    DiscKeyExpired,
    DiscUnreadable,
    DiscInsufficientSpace,
    DiscChanged,
    DiscNoDestination,
    DiscNotADiscFolder,
    DiscFailedPrefix,
    Configuration,
    EncoderLabel,
    VmafDisabled,
    VmafEnabledOpen,
    DepsNotAvailable,

    // ── Explorer ─────────────────────────────────────────────────────────────
    CurrentDirectory,
    SelectVideoFile,
    SelectFolder,
    SelectedCount,
    NoVideoFiles,
    ScanningFiles,

    // ── File confirm ─────────────────────────────────────────────────────────
    ConfirmSelection,
    Files,
    FilesSelectedCount,

    // ── Track config ─────────────────────────────────────────────────────────
    FileLabel,
    ResolutionLabel,
    TypeLabel,
    ModeLabel,
    OutputFileLabel,
    RemuxOnly,
    EncodeVideo,
    VideoInfo,
    ScrollDetails,
    DiscOperationRunning,
    DetectingEncoder,
    AudioTracks,
    SubtitleTracks,
    SpaceToToggle,
    ForcedTag,
    Unknown,

    // ── Dolby Vision dialog ──────────────────────────────────────────────────
    DvDialogTitle,
    DvDialogPrompt,
    DvOptionKeep,
    DvOptionKeepDesc,
    DvOptionHdr10,
    DvOptionHdr10Desc,
    DvP5Warning,
    DvRecommended,
    DvRequiresSvt,
    DvModeHelp,
    DvKeptTag,
    DvConvertedTag,
    UseRecommended,

    // ── Queue ────────────────────────────────────────────────────────────────
    AnalyzingFilesTitle,
    Encoding,
    ConversionQueue,
    Waiting,
    Complete,
    StatusAnalyzing,
    StatusConfiguring,
    StatusReady,
    StatusVerifying,
    StatusSearching,
    StatusDone,
    Elapsed,
    Eta,
    Cancelled,
    Error,

    // ── Finish ───────────────────────────────────────────────────────────────
    ConversionComplete,
    Success,
    QualityWarning,
    SourceLabel,
    OutputLabel,
    ReductionLabel,
    SizeIncrease,
    SourceFileDeleted,
    SourceKept,
    KeepDvConverted,
    KeepAudioTranscoded,
    KeepSubtitleChanged,
    KeepDvProfile7,
    KeepChromaOrBitDepth,
    KeepStreamsUnchecked,
    KeepExtraStreams,
    KeepAttachments,
    KeepCancelled,
    KeepOutputChanged,
    KeepFlushFailed,
    KeepSymlink,
    KeepSourceChanged,
    KeepDeleteFailed,
    KeepLedgerUnwritable,
    KeepPictureProcessed,
    KeepHdr10PlusDropped,
    TimeLabel,
    ResultTitle,
    Summary,
    Results,
    Converted,
    Skipped,
    Errors,
    TotalSpaceSaved,
    TotalSpaceIncreased,
    TotalTime,
    ThresholdLabel,
    SourceDeletedTag,
    SourceKeptTag,

    // ── Quality descriptions ─────────────────────────────────────────────────
    QualExcellent,
    QualVeryGood,
    QualGood,
    QualFair,
    QualPoor,
    QualBad,

    // ── Confirm dialog ───────────────────────────────────────────────────────
    CancelEncodingTitle,
    CancelEncodingPrompt,
    CancelDiscTitle,
    CancelDiscPrompt,
    ExitAppTitle,
    ExitAppPrompt,
    ExitAppUnsavedPrompt,
    DiscardConfigTitle,
    DiscardConfigPrompt,
    CancelAnalysisTitle,
    CancelAnalysisPrompt,
    FinishResetPrompt,
    Yes,
    No,

    // ── Config screen ────────────────────────────────────────────────────────
    Settings,
    SavedExclaim,
    UnsavedChanges,
    InvalidAddress,
    InvalidPort,
    InvalidContainer,
    InvalidAuthToken,
    OutputDirectoryMissing,
    OutputDirectoryInvalid,
    BrowseRootRequired,
    QueueUnreadable,
    BrowseRootInvalid,
    StagingDirectoryInvalid,
    MakemkvconInvalid,
    TokenTooShort,
    OutputDirectoryOutsideBrowseRoot,
    SettingsRestoreFailed,
    BrowseRootExcludesJobs,
    QueuedRipsNeedOutputDirectory,
    QueuedRipsPinStagingDirectory,
    ThresholdTooLowToDelete,
    CfgGroupTracks,
    CfgGroupDisc,
    CfgVmafThreshold,
    CfgVmafEnabled,
    CfgDeleteSource,
    CfgCrfMode,
    CrfModeFixed,
    CrfModeAuto,
    CrfModeHint,
    CfgSvtPreset,
    CfgNvencPreset,
    CfgQualityPreset,
    QpLow,
    QpMedium,
    QpHigh,
    QpCustom,
    CfgRfSd,
    CfgRfHd,
    CfgRfFullHd,
    CfgRfFullHdHdr,
    CfgRfFullHdDv,
    CfgRfUhd,
    CfgRfUhdHdr,
    CfgRfUhdDv,
    CfgFilmGrain,
    CfgQsvQuality,
    CfgAmfQuality,
    EncoderSvtAv1,
    VmafMinScore,
    CfgOutputSuffix,
    CfgOutputContainer,
    CfgSameDirectory,
    CfgAudioLanguages,
    CfgSubtitleLanguages,
    CfgLanguage,
    GroupAppearance,
    CfgTheme,
    ThemePreview,
    ThemeHint,
    CfgIcons,
    CfgBorders,
    CfgMotion,
    BordersRounded,
    BordersPlain,
    IconsHint,
    MotionHint,
    AppearanceLoadFailed,
    AppearanceSaveFailed,
    AppearanceOnlySaved,
    SettingsSavePending,
    CfgDaemonAutostart,
    CfgDaemonAutostartHint,
    CfgDaemonBindAddress,
    CfgDaemonPort,
    CfgDaemonBrowseRoot,
    CfgMakemkvconPath,
    CfgStagingDirectory,
    CfgCrop,
    CfgDeinterlace,
    CfgInverseTelecine,
    CfgDiscRipsOnly,
    CfgDeleteProcessedSource,
    DeleteProcessedSourceWarning,
    CfgDeleteHdr10PlusSource,
    DeleteHdr10PlusSourceWarning,
    Hdr10PlusDroppedHint,
    InverseTelecineHint,
    CfgDaemonAuthToken,
    CfgDaemonAllowInsecureLan,
    CfgDaemonBehindProxy,

    // ── Daemon mode ──────────────────────────────────────────────────────────
    DaemonLegacyConsent,
    DaemonManualLan,
    DaemonListening,
    DaemonPublicHttp,
    DaemonPublicHttpRefused,
    DaemonTokenGenerated,
    EncoderUnavailable,
    ConfigUnreadableRefused,
    DaemonShuttingDown,
    DaemonStarted,
    DaemonStartFailed,
    DaemonAlreadyRunning,
    DaemonRefusedTuiEncoding,
    DaemonRunning,
    DaemonNotRunning,
    DaemonStopped,
    DaemonStopFailed,
    DaemonStopHint,
    DaemonServiceInstalled,
    DaemonServiceStillStarting,
    DaemonServiceUninstalled,
    DaemonServiceFailed,
    DaemonServiceUnsupported,
    DaemonServiceLingerHint,
    DaemonAutostartOn,
    DaemonAutostartOff,

    // ── TUI screens ─────────────────────────────────────────────────────────
    ClearFinished,
    SelectFolderRecursive,
    TracksTitle,
    TracksLocked,
    ApplyRemaining,
    TracksApplied,
    SelectAll,
    ClearAll,
    RemovedFinished,
    NothingAdded,
    RemoveFromQueue,
    GroupGeneral,
    GroupQuality,
    GroupPerformance,
    GroupOutput,
    GroupAudio,
    GroupDaemon,
    GroupVideo,
    PictureCropped,
    PictureDeinterlaced,
    PictureInverseTelecined,
    GroupRateFactors,
    CfgOutputDirectory,
    CfgSelectAllFallback,
    CfgAudioModeOpus,
    RestartRequired,
    DeleteSourceWarning,
    BackToQueue,
    ConfirmTracks,
    ErrOutsideBrowseRoot,
    ErrPathMissing,
    ErrNotVideoFile,
    ErrNotDirectory,
    ErrReadDirectory,
    ErrJobEncoding,
    ErrJobNotEditable,
    ErrJobRipping,
    ErrScanRunning,
    ErrScanDiscFirst,
    ErrAutostartLocalOnly,
    ErrIo,
    ErrAnalysisFailed,
    ErrConfigFailed,
    ErrVmafFailed,
    ErrParseFailed,
    ErrCommandFailed,
    ErrAnalysisPanicked,
    ErrNoVideoStream,
    ErrMissingDecoder,
    ErrSourceChangedSinceAnalysis,
    ErrSourceChangedWhilePreparing,
    ErrSourceHoldFailed,
    ErrOutputIsInput,
    ErrOutputExists,
    ErrOutputAppeared,
    ErrEncodeShort,
    ErrFfmpegFailed,
    ErrPathNotUtf8,
    ErrEncodePanicked,
    Browse,
    RemoveRipPrompt,
    ClearFinishedRipPrompt,
    TerminalTooSmall,
    DaemonVersionMismatch,
    DaemonUnreachable,
    DaemonUnreachableRetrying,
    DaemonTokenRejected,
    JobRemovedByDaemon,
    TracksNotConfirmed,
    NoAudioSelected,
    DaemonRestartedEditDiscarded,
    DaemonRequestFailed,
    HostSettingsReadOnly,
    DepsTitle,
    DepFfmpeg,
    DepHevc,
    DepH264,
    DepVc1,
    DepSvtAv1,
    DepVmaf,
    DepOpus,
    DepLibplacebo,
    DepMakemkv,
    DepInstalled,
    DepMissing,
    DepCopyCommand,
    DepCopied,
    DepNoCommand,
    Retry,
    RetryAll,
    RetryRefused,
    ErrJobNotEncoding,
    SkipFile,
    SkipFilePrompt,
    CopyPath,
    PathCopied,
    FinishedWithErrors,
    ApplyRemainingPrompt,
    ApplyRemainingDiffers,
    ValueNone,
    DescRateFactorAuto,
    ValueNotSet,
    ValueUnrestricted,
    ValueAutomatic,
    ValueSystemTemp,
    ValueAllTracks,
    DescLanguage,
    DescEncoder,
    DescBorders,
    DescSvtPreset,
    DescNvencPreset,
    DescQualityPreset,
    DescVmafEnabled,
    DescVmafThreshold,
    DescRateFactor,
    DescFilmGrain,
    DescOutputSuffix,
    DescOutputContainer,
    DescSameDirectory,
    DescOutputDirectory,
    DescTrackLanguages,
    DescSelectAllFallback,
    DescAudioMode,
    DescOpusBitrate,
    DescSkipOpus,
    DescCrop,
    DescDeinterlace,
    DescDiscRipsOnly,
    DescBindAddress,
    DescPort,
    DescBrowseRoot,
    DescAccessToken,
    InsecureLanWarning,
    DescBehindProxy,
    DescMakemkvconPath,
    DescStagingDirectory,
    EditValue,
    InvalidNumber,
    InvalidWholeNumber,
    NextSection,
    PreviousSection,
    ShowHidden,
    HideHidden,
    Search,
    RemoveFromList,
    WorkContinues,
    FinishingRequests,
    ExitAppAllPrompt,
    Help,
    HelpShiftNote,
    FirstLast,
    TenRows,
}

/// Resolve a message key for the given language.
#[allow(clippy::too_many_lines)]
pub fn t(lang: Language, msg: Msg) -> &'static str {
    use Language::{
        Chinese as Zh, English as En, French as Fr, German as De, Italian as It, Spanish as Es,
    };
    match msg {
        // ── Shared help / action words ───────────────────────────────────────
        Msg::Navigate => match lang {
            En => "Navigate",
            It => "Naviga",
            Es => "Navegar",
            Fr => "Naviguer",
            De => "Navigieren",
            Zh => "导航",
        },
        Msg::MoveUp => match lang {
            En => "Move up",
            It => "Sposta su",
            Es => "Mover arriba",
            Fr => "Monter",
            De => "Nach oben",
            Zh => "上移",
        },
        Msg::Select => match lang {
            En => "Select",
            It => "Seleziona",
            Es => "Seleccionar",
            Fr => "Sélectionner",
            De => "Auswählen",
            Zh => "选择",
        },
        Msg::Proceed => match lang {
            En => "Proceed",
            It => "Procedi",
            Es => "Continuar",
            Fr => "Continuer",
            De => "Weiter",
            Zh => "继续",
        },
        Msg::Back => match lang {
            En => "Back",
            It => "Indietro",
            Es => "Atrás",
            Fr => "Retour",
            De => "Zurück",
            Zh => "返回",
        },
        Msg::Toggle => match lang {
            En => "Toggle",
            It => "Attiva/disattiva",
            Es => "Alternar",
            Fr => "Basculer",
            De => "Umschalten",
            Zh => "切换",
        },
        Msg::Quit => match lang {
            En => "Quit",
            It => "Esci",
            Es => "Salir",
            Fr => "Quitter",
            De => "Beenden",
            Zh => "退出",
        },
        Msg::Continue => match lang {
            En => "Continue",
            It => "Continua",
            Es => "Continuar",
            Fr => "Continuer",
            De => "Fortfahren",
            Zh => "继续",
        },
        Msg::Cancel => match lang {
            En => "Cancel",
            It => "Annulla",
            Es => "Cancelar",
            Fr => "Annuler",
            De => "Abbrechen",
            Zh => "取消",
        },
        Msg::Confirm => match lang {
            En => "Confirm",
            It => "Conferma",
            Es => "Confirmar",
            Fr => "Confirmer",
            De => "Bestätigen",
            Zh => "确认",
        },
        Msg::NewConversion => match lang {
            En => "New conversion",
            It => "Nuova conversione",
            Es => "Nueva conversión",
            Fr => "Nouvelle conversion",
            De => "Neue Konvertierung",
            Zh => "新建转换",
        },
        Msg::Adjust => match lang {
            En => "Adjust",
            It => "Regola",
            Es => "Ajustar",
            Fr => "Ajuster",
            De => "Anpassen",
            Zh => "调整",
        },
        Msg::EditText => match lang {
            En => "Edit text",
            It => "Modifica testo",
            Es => "Editar texto",
            Fr => "Modifier le texte",
            De => "Text bearbeiten",
            Zh => "编辑文本",
        },
        Msg::Save => match lang {
            En => "Save",
            It => "Salva",
            Es => "Guardar",
            Fr => "Enregistrer",
            De => "Speichern",
            Zh => "保存",
        },
        Msg::SwitchPanel => match lang {
            En => "Switch panel",
            It => "Cambia pannello",
            Es => "Cambiar panel",
            Fr => "Changer de panneau",
            De => "Bereich wechseln",
            Zh => "切换面板",
        },
        Msg::SwitchMode => match lang {
            En => "Switch mode",
            It => "Cambia modalità",
            Es => "Cambiar modo",
            Fr => "Changer de mode",
            De => "Modus wechseln",
            Zh => "切换模式",
        },
        Msg::AllAudio => match lang {
            En => "All audio",
            It => "Tutto l'audio",
            Es => "Todo el audio",
            Fr => "Tout l'audio",
            De => "Alle Audio",
            Zh => "全部音频",
        },
        Msg::AllSubs => match lang {
            En => "All subs",
            It => "Tutti i sottotitoli",
            Es => "Todos los subtítulos",
            Fr => "Tous les sous-titres",
            De => "Alle Untertitel",
            Zh => "全部字幕",
        },
        Msg::CopyTracks => match lang {
            En => "Copy",
            It => "Copia",
            Es => "Copiar",
            Fr => "Copier",
            De => "Kopieren",
            Zh => "复制",
        },
        Msg::ToOpus => match lang {
            En => "To Opus",
            It => "In Opus",
            Es => "A Opus",
            Fr => "En Opus",
            De => "Zu Opus",
            Zh => "转为 Opus",
        },
        Msg::AllOpus => match lang {
            En => "All to Opus",
            It => "Tutto in Opus",
            Es => "Todo a Opus",
            Fr => "Tout en Opus",
            De => "Alles zu Opus",
            Zh => "全部转为 Opus",
        },
        Msg::AddToQueue => match lang {
            En => "Add to queue",
            It => "Aggiungi alla coda",
            Es => "Añadir a la cola",
            Fr => "Ajouter à la file",
            De => "Zur Warteschlange hinzufügen",
            Zh => "添加到队列",
        },
        Msg::AlreadyOpus => match lang {
            En => "already Opus",
            It => "già Opus",
            Es => "ya es Opus",
            Fr => "déjà Opus",
            De => "bereits Opus",
            Zh => "已是 Opus",
        },
        Msg::SubtitleNotIncluded => match lang {
            En => "not included: unsupported by the container",
            It => "non incluso: il contenitore non lo supporta",
            Es => "no incluido: el contenedor no lo admite",
            Fr => "non inclus : le conteneur ne le prend pas en charge",
            De => "nicht enthalten: vom Container nicht unterstützt",
            Zh => "不包含：容器不支持",
        },
        Msg::OpusUnavailable => match lang {
            En => "libopus missing",
            It => "libopus assente",
            Es => "falta libopus",
            Fr => "libopus absent",
            De => "libopus fehlt",
            Zh => "缺少 libopus",
        },
        Msg::AudioMode => match lang {
            En => "Audio tracks",
            It => "Tracce audio",
            Es => "Pistas de audio",
            Fr => "Pistes audio",
            De => "Audiospuren",
            Zh => "音频轨道",
        },
        Msg::OpusBitratePerChannel => match lang {
            En => "Opus kbps per channel",
            It => "Opus kbps per canale",
            Es => "Opus kbps por canal",
            Fr => "Opus kbps par canal",
            De => "Opus kbps pro Kanal",
            Zh => "每声道 Opus kbps",
        },
        Msg::SkipAlreadyOpus => match lang {
            En => "Skip tracks already in Opus",
            It => "Salta tracce già in Opus",
            Es => "Omitir pistas ya en Opus",
            Fr => "Ignorer les pistes déjà en Opus",
            De => "Bereits in Opus vorliegende Spuren überspringen",
            Zh => "跳过已是 Opus 的轨道",
        },
        Msg::OpenFolderAction => match lang {
            En => "Open folder",
            It => "Apri cartella",
            Es => "Abrir carpeta",
            Fr => "Ouvrir le dossier",
            De => "Ordner öffnen",
            Zh => "打开文件夹",
        },
        Msg::SelectThisFolder => match lang {
            En => "Select this folder",
            It => "Seleziona questa cartella",
            Es => "Seleccionar esta carpeta",
            Fr => "Sélectionner ce dossier",
            De => "Diesen Ordner wählen",
            Zh => "选择此文件夹",
        },
        Msg::SelectCurrentFolder => match lang {
            En => "Select current folder",
            It => "Seleziona la cartella corrente",
            Es => "Seleccionar la carpeta actual",
            Fr => "Sélectionner le dossier actuel",
            De => "Aktuellen Ordner wählen",
            Zh => "选择当前文件夹",
        },
        Msg::SwitchFile => match lang {
            En => "Switch file",
            It => "Cambia file",
            Es => "Cambiar archivo",
            Fr => "Changer de fichier",
            De => "Datei wechseln",
            Zh => "切换文件",
        },
        Msg::Cancelling => match lang {
            En => "Cancelling…",
            It => "Annullamento…",
            Es => "Cancelando…",
            Fr => "Annulation…",
            De => "Wird abgebrochen…",
            Zh => "正在取消…",
        },

        // ── Home ─────────────────────────────────────────────────────────────
        Msg::MenuTitle => match lang {
            En | It | Fr => "Menu",
            Es => "Menú",
            De => "Menü",
            Zh => "菜单",
        },
        Msg::Connected => match lang {
            En => "Connected",
            It => "Connesso",
            Es => "Conectado",
            Fr => "Connecté",
            De => "Verbunden",
            Zh => "已连接",
        },
        Msg::Disconnected => match lang {
            En => "Disconnected",
            It => "Disconnesso",
            Es => "Desconectado",
            Fr => "Déconnecté",
            De => "Getrennt",
            Zh => "连接中断",
        },
        Msg::QueueEmpty => match lang {
            En => "Queue is empty",
            It => "Coda vuota",
            Es => "Cola vacía",
            Fr => "File d’attente vide",
            De => "Warteschlange leer",
            Zh => "队列为空",
        },
        Msg::SelectedFile => match lang {
            En => "Selected file",
            It => "File selezionato",
            Es => "Archivo seleccionado",
            Fr => "Fichier sélectionné",
            De => "Ausgewählte Datei",
            Zh => "选中的文件",
        },
        Msg::Session => match lang {
            En | Fr => "Session",
            It => "Sessione",
            Es => "Sesión",
            De => "Sitzung",
            Zh => "本次任务",
        },
        Msg::DiscActivity => match lang {
            En => "Disc operation in progress",
            It => "Operazione sul disco in corso",
            Es => "Operación de disco en curso",
            Fr => "Opération sur le disque en cours",
            De => "Disc-Vorgang läuft",
            Zh => "正在处理光盘",
        },
        Msg::VerificationFailed => match lang {
            En => "Verification failed",
            It => "Verifica non riuscita",
            Es => "Falló la verificación",
            Fr => "Échec de la vérification",
            De => "Prüfung fehlgeschlagen",
            Zh => "验证失败",
        },
        Msg::AppTitle => match lang {
            En => "AV1 Video Converter",
            It => "Convertitore video AV1",
            Es => "Conversor de video AV1",
            Fr => "Convertisseur vidéo AV1",
            De => "AV1-Videokonverter",
            Zh => "AV1 视频转换器",
        },
        Msg::HomeOpenFile => match lang {
            En => "Open video file",
            It => "Apri file video",
            Es => "Abrir archivo de video",
            Fr => "Ouvrir un fichier vidéo",
            De => "Videodatei öffnen",
            Zh => "打开视频文件",
        },
        Msg::HomeOpenFolder => match lang {
            En => "Open folder",
            It => "Apri cartella",
            Es => "Abrir carpeta",
            Fr => "Ouvrir un dossier",
            De => "Ordner öffnen",
            Zh => "打开文件夹",
        },
        Msg::HomeOpenFolderRecursive => match lang {
            En => "Open folder (recursive)",
            It => "Apri cartella (ricorsivo)",
            Es => "Abrir carpeta (recursivo)",
            Fr => "Ouvrir un dossier (récursif)",
            De => "Ordner öffnen (rekursiv)",
            Zh => "打开文件夹（递归）",
        },
        Msg::HomeRipDisc => match lang {
            En => "Rip DVD / Blu-ray",
            It => "Estrai da DVD / Blu-ray",
            Es => "Extraer de DVD / Blu-ray",
            Fr => "Extraire un DVD / Blu-ray",
            De => "DVD / Blu-ray auslesen",
            Zh => "翻录 DVD / 蓝光",
        },
        Msg::DiscSelectDrive => match lang {
            En => "Select Drive",
            It => "Seleziona unità",
            Es => "Seleccionar unidad",
            Fr => "Choisir le lecteur",
            De => "Laufwerk wählen",
            Zh => "选择光驱",
        },
        Msg::DiscNothingSelected => match lang {
            En => "Mark a title with Space before ripping.",
            It => "Contrassegna un titolo con Spazio prima di estrarre.",
            Es => "Marca un título con Espacio antes de extraer.",
            Fr => "Marquez un titre avec Espace avant d'extraire.",
            De => "Markieren Sie vor dem Auslesen einen Titel mit der Leertaste.",
            Zh => "开始翻录前请用空格键标记标题。",
        },
        Msg::DiscSelectTitles => match lang {
            En => "Select Titles",
            It => "Seleziona titoli",
            Es => "Seleccionar títulos",
            Fr => "Choisir les titres",
            De => "Titel wählen",
            Zh => "选择标题",
        },
        Msg::DiscOpenFolder => match lang {
            En => "Open a disc folder…",
            It => "Apri una cartella disco…",
            Es => "Abrir una carpeta de disco…",
            Fr => "Ouvrir un dossier de disque…",
            De => "Disc-Ordner öffnen…",
            Zh => "打开光盘文件夹…",
        },
        Msg::DiscSelectFolder => match lang {
            En => "Select Disc Folder",
            It => "Seleziona cartella disco",
            Es => "Seleccionar carpeta de disco",
            Fr => "Choisir le dossier du disque",
            De => "Disc-Ordner wählen",
            Zh => "选择光盘文件夹",
        },
        Msg::DiscScanThisFolder => match lang {
            En => "Scan this disc",
            It => "Analizza questo disco",
            Es => "Analizar este disco",
            Fr => "Analyser ce disque",
            De => "Diese Disc lesen",
            Zh => "扫描此光盘",
        },
        Msg::DiscScanThisImage => match lang {
            En => "Scan disc image",
            It => "Analizza immagine disco",
            Es => "Analizar imagen de disco",
            Fr => "Analyser l'image disque",
            De => "Disc-Abbild lesen",
            Zh => "扫描光盘映像",
        },
        Msg::DiscScanning => match lang {
            En => "Scanning disc…",
            It => "Scansione del disco…",
            Es => "Analizando el disco…",
            Fr => "Analyse du disque…",
            De => "Disc wird gelesen…",
            Zh => "正在扫描光盘…",
        },
        Msg::DiscDiscovering => match lang {
            En => "Discovering optical drives…",
            It => "Ricerca delle unità ottiche…",
            Es => "Buscando unidades ópticas…",
            Fr => "Recherche des lecteurs optiques…",
            De => "Optische Laufwerke werden gesucht…",
            Zh => "正在查找光驱…",
        },
        Msg::DiscNoTitles => match lang {
            En => "No titles found on this disc",
            It => "Nessun titolo trovato su questo disco",
            Es => "No se encontraron títulos en este disco",
            Fr => "Aucun titre trouvé sur ce disque",
            De => "Keine Titel auf dieser Disc gefunden",
            Zh => "此光盘上未找到标题",
        },
        Msg::DiscRipAction => match lang {
            En => "Rip",
            It => "Estrai",
            Es => "Extraer",
            Fr => "Extraire",
            De => "Auslesen",
            Zh => "翻录",
        },
        Msg::DiscChapterCount => match lang {
            En => "{n} chapters",
            It => "{n} capitoli",
            Es => "{n} capítulos",
            Fr => "{n} chapitres",
            De => "{n} Kapitel",
            Zh => "{n} 个章节",
        },
        Msg::StatusRipping => match lang {
            En => "Ripping",
            It => "Estrazione",
            Es => "Extrayendo",
            Fr => "Extraction",
            De => "Wird ausgelesen",
            Zh => "翻录中",
        },
        Msg::DiscNotInstalled => match lang {
            En => {
                "MakeMKV was not found. Install it from makemkv.com, or set makemkvcon_path under [disc] in config.toml."
            }
            It => {
                "MakeMKV non trovato. Installalo da makemkv.com oppure imposta makemkvcon_path in [disc] nel file config.toml."
            }
            Es => {
                "No se encontró MakeMKV. Instálalo desde makemkv.com o define makemkvcon_path en [disc] dentro de config.toml."
            }
            Fr => {
                "MakeMKV est introuvable. Installez-le depuis makemkv.com ou renseignez makemkvcon_path dans [disc] du fichier config.toml."
            }
            De => {
                "MakeMKV wurde nicht gefunden. Installieren Sie es von makemkv.com oder tragen Sie makemkvcon_path unter [disc] in config.toml ein."
            }
            Zh => {
                "未找到 MakeMKV。请从 makemkv.com 安装，或在 config.toml 的 [disc] 中设置 makemkvcon_path。"
            }
        },
        Msg::DiscNoDrive => match lang {
            En => "No optical drive was found",
            It => "Nessuna unità ottica trovata",
            Es => "No se encontró ninguna unidad óptica",
            Fr => "Aucun lecteur optique trouvé",
            De => "Kein optisches Laufwerk gefunden",
            Zh => "未找到光驱",
        },
        Msg::DiscDriveEmpty => match lang {
            En => "The drive is empty. Insert a disc and try again.",
            It => "L'unità è vuota. Inserisci un disco e riprova.",
            Es => "La unidad está vacía. Inserta un disco e inténtalo de nuevo.",
            Fr => "Le lecteur est vide. Insérez un disque et réessayez.",
            De => "Das Laufwerk ist leer. Legen Sie eine Disc ein und versuchen Sie es erneut.",
            Zh => "光驱是空的。请放入光盘后重试。",
        },
        Msg::DiscPermissionDenied => match lang {
            En => {
                "The drive could not be opened: permission denied. On Linux, add your user to the 'cdrom' group."
            }
            It => {
                "Impossibile aprire l'unità: permesso negato. Su Linux aggiungi il tuo utente al gruppo 'cdrom'."
            }
            Es => {
                "No se pudo abrir la unidad: permiso denegado. En Linux, añade tu usuario al grupo 'cdrom'."
            }
            Fr => {
                "Impossible d'ouvrir le lecteur : permission refusée. Sous Linux, ajoutez votre utilisateur au groupe « cdrom »."
            }
            De => {
                "Das Laufwerk konnte nicht geöffnet werden: Zugriff verweigert. Fügen Sie Ihren Benutzer unter Linux der Gruppe „cdrom“ hinzu."
            }
            Zh => "无法打开光驱：权限被拒绝。在 Linux 上，请将您的用户加入 cdrom 组。",
        },
        Msg::DiscKeyExpired => match lang {
            En => {
                "MakeMKV's Blu-ray key has expired. Refresh it in MakeMKV; this is not a fault of this tool. DVDs are unaffected."
            }
            It => {
                "La chiave Blu-ray di MakeMKV è scaduta. Aggiornala in MakeMKV: non è un difetto di questo programma. I DVD non sono interessati."
            }
            Es => {
                "La clave Blu-ray de MakeMKV ha caducado. Actualízala en MakeMKV; no es un fallo de esta herramienta. Los DVD no se ven afectados."
            }
            Fr => {
                "La clé Blu-ray de MakeMKV a expiré. Renouvelez-la dans MakeMKV ; ce n'est pas un défaut de cet outil. Les DVD ne sont pas concernés."
            }
            De => {
                "Der Blu-ray-Schlüssel von MakeMKV ist abgelaufen. Erneuern Sie ihn in MakeMKV; das ist kein Fehler dieses Programms. DVDs sind nicht betroffen."
            }
            Zh => {
                "MakeMKV 的蓝光密钥已过期。请在 MakeMKV 中更新，这不是本工具的问题。DVD 不受影响。"
            }
        },
        Msg::DiscUnreadable => match lang {
            En => {
                "The disc could not be read. It may be damaged, unsupported, or have been ejected."
            }
            It => {
                "Impossibile leggere il disco. Potrebbe essere danneggiato, non supportato o essere stato espulso."
            }
            Es => {
                "No se pudo leer el disco. Puede estar dañado, no ser compatible o haber sido expulsado."
            }
            Fr => {
                "Le disque n'a pas pu être lu. Il est peut-être endommagé, non pris en charge ou a été éjecté."
            }
            De => {
                "Die Disc konnte nicht gelesen werden. Sie ist möglicherweise beschädigt, nicht unterstützt oder wurde ausgeworfen."
            }
            Zh => "无法读取光盘。它可能已损坏、不受支持或已被弹出。",
        },
        Msg::DiscInsufficientSpace => match lang {
            En => "Not enough free space in the staging directory for this title",
            It => "Spazio insufficiente nella cartella di staging per questo titolo",
            Es => "No hay espacio suficiente en la carpeta temporal para este título",
            Fr => "Espace insuffisant dans le dossier temporaire pour ce titre",
            De => "Nicht genug freier Speicher im Zwischenordner für diesen Titel",
            Zh => "暂存目录中没有足够空间存放此标题",
        },
        Msg::DiscChanged => match lang {
            En => "The disc in the drive is not the one that was scanned. Scan it again.",
            It => "Il disco nell'unità non è quello analizzato. Ripeti la scansione.",
            Es => "El disco de la unidad no es el que se analizó. Vuelve a analizarlo.",
            Fr => {
                "Le disque dans le lecteur n'est pas celui qui a été analysé. Relancez l'analyse."
            }
            De => "Die Disc im Laufwerk ist nicht die zuvor gelesene. Lesen Sie sie erneut ein.",
            Zh => "光驱中的光盘不是之前扫描的那张。请重新扫描。",
        },
        Msg::DiscNoDestination => match lang {
            En => {
                "Set an output directory in Settings before ripping: the encode cannot be written to the staging directory."
            }
            It => {
                "Imposta una cartella di output nelle impostazioni prima di estrarre: la codifica non può essere scritta nella cartella di staging."
            }
            Es => {
                "Define una carpeta de salida en los ajustes antes de extraer: la codificación no puede escribirse en la carpeta temporal."
            }
            Fr => {
                "Choisissez un dossier de sortie dans les paramètres avant d'extraire : l'encodage ne peut pas être écrit dans le dossier temporaire."
            }
            De => {
                "Legen Sie vor dem Auslesen einen Ausgabeordner in den Einstellungen fest: Die Kodierung kann nicht in den Zwischenordner geschrieben werden."
            }
            Zh => "翻录前请在设置中指定输出目录：编码结果不能写入暂存目录。",
        },
        Msg::DiscNotADiscFolder => match lang {
            En => {
                "That is not a ripped disc: pick a folder holding VIDEO_TS or BDMV, or an ISO image."
            }
            It => {
                "Questo non è un disco copiato: scegli una cartella che contenga VIDEO_TS o BDMV, oppure un'immagine ISO."
            }
            Es => {
                "Eso no es un disco copiado: elige una carpeta que contenga VIDEO_TS o BDMV, o una imagen ISO."
            }
            Fr => {
                "Ce n'est pas un disque copié : choisissez un dossier contenant VIDEO_TS ou BDMV, ou une image ISO."
            }
            De => {
                "Das ist keine kopierte Disc: Wählen Sie einen Ordner mit VIDEO_TS oder BDMV oder ein ISO-Abbild."
            }
            Zh => "这不是已复制的光盘：请选择包含 VIDEO_TS 或 BDMV 的文件夹，或一个 ISO 映像。",
        },
        Msg::DiscFailedPrefix => match lang {
            En => "MakeMKV reported",
            It => "MakeMKV ha segnalato",
            Es => "MakeMKV informó",
            Fr => "MakeMKV a signalé",
            De => "MakeMKV meldet",
            Zh => "MakeMKV 报告",
        },
        Msg::Configuration => match lang {
            En | Fr => "Configuration",
            It => "Configurazione",
            Es => "Configuración",
            De => "Konfiguration",
            Zh => "配置",
        },
        Msg::EncoderLabel => match lang {
            En | It | De => "Encoder",
            Es => "Codificador",
            Fr => "Encodeur",
            Zh => "编码器",
        },
        Msg::VmafDisabled => match lang {
            En => "VMAF quality validation disabled",
            It => "Validazione qualità VMAF disattivata",
            Es => "Validación de calidad VMAF desactivada",
            Fr => "Validation de qualité VMAF désactivée",
            De => "VMAF-Qualitätsprüfung deaktiviert",
            Zh => "VMAF 质量验证已禁用",
        },
        Msg::VmafEnabledOpen => match lang {
            En => "VMAF quality validation enabled (threshold: ",
            It => "Validazione qualità VMAF attiva (soglia: ",
            Es => "Validación de calidad VMAF activada (umbral: ",
            Fr => "Validation de qualité VMAF activée (seuil : ",
            De => "VMAF-Qualitätsprüfung aktiv (Schwelle: ",
            Zh => "VMAF 质量验证已启用（阈值：",
        },
        Msg::DepsNotAvailable => match lang {
            En => "Required dependencies not available",
            It => "Dipendenze richieste non disponibili",
            Es => "Dependencias requeridas no disponibles",
            Fr => "Dépendances requises non disponibles",
            De => "Erforderliche Abhängigkeiten nicht verfügbar",
            Zh => "所需依赖项不可用",
        },

        // ── Explorer ─────────────────────────────────────────────────────────
        Msg::CurrentDirectory => match lang {
            En => "Current Directory",
            It => "Cartella corrente",
            Es => "Carpeta actual",
            Fr => "Dossier actuel",
            De => "Aktueller Ordner",
            Zh => "当前目录",
        },
        Msg::SelectVideoFile => match lang {
            En => "Select Video File",
            It => "Seleziona file video",
            Es => "Seleccionar archivo de video",
            Fr => "Sélectionner un fichier vidéo",
            De => "Videodatei wählen",
            Zh => "选择视频文件",
        },
        Msg::SelectFolder => match lang {
            En => "Select Folder",
            It => "Seleziona cartella",
            Es => "Seleccionar carpeta",
            Fr => "Sélectionner un dossier",
            De => "Ordner wählen",
            Zh => "选择文件夹",
        },
        Msg::SelectedCount => match lang {
            En => "{n} selected",
            It => "{n} selezionati",
            Es => "{n} seleccionados",
            Fr => "{n} sélectionnés",
            De => "{n} ausgewählt",
            Zh => "已选择 {n} 个",
        },
        Msg::NoVideoFiles => match lang {
            En => "No video files found in this folder",
            It => "Nessun file video trovato in questa cartella",
            Es => "No se encontraron archivos de video en esta carpeta",
            Fr => "Aucun fichier vidéo trouvé dans ce dossier",
            De => "Keine Videodateien in diesem Ordner gefunden",
            Zh => "此文件夹中未找到视频文件",
        },
        Msg::ScanningFiles => match lang {
            En => "Scanning files…",
            It => "Scansione dei file…",
            Es => "Escaneando archivos…",
            Fr => "Analyse des fichiers…",
            De => "Dateien werden durchsucht…",
            Zh => "正在扫描文件…",
        },

        // ── File confirm ─────────────────────────────────────────────────────
        Msg::ConfirmSelection => match lang {
            En => "Confirm Selection",
            It => "Conferma selezione",
            Es => "Confirmar selección",
            Fr => "Confirmer la sélection",
            De => "Auswahl bestätigen",
            Zh => "确认选择",
        },
        Msg::Files => match lang {
            En => "Files",
            It => "File",
            Es => "Archivos",
            Fr => "Fichiers",
            De => "Dateien",
            Zh => "文件",
        },
        Msg::FilesSelectedCount => match lang {
            En => "{n} files selected",
            It => "{n} file selezionati",
            Es => "{n} archivos seleccionados",
            Fr => "{n} fichiers sélectionnés",
            De => "{n} Dateien ausgewählt",
            Zh => "已选择 {n} 个文件",
        },

        // ── Track config ─────────────────────────────────────────────────────
        Msg::FileLabel => match lang {
            En | It => "File",
            Es => "Archivo",
            Fr => "Fichier",
            De => "Datei",
            Zh => "文件",
        },
        Msg::ResolutionLabel => match lang {
            En => "Resolution",
            It => "Risoluzione",
            Es => "Resolución",
            Fr => "Résolution",
            De => "Auflösung",
            Zh => "分辨率",
        },
        Msg::TypeLabel => match lang {
            En | Fr => "Type",
            It | Es => "Tipo",
            De => "Typ",
            Zh => "类型",
        },
        Msg::ModeLabel => match lang {
            En | Fr => "Mode",
            It => "Modalità",
            Es => "Modo",
            De => "Modus",
            Zh => "模式",
        },
        Msg::OutputFileLabel => match lang {
            En => "Output File",
            It => "File di output",
            Es => "Archivo de salida",
            Fr => "Fichier de sortie",
            De => "Ausgabedatei",
            Zh => "输出文件",
        },
        Msg::RemuxOnly => match lang {
            En => "Remux Only (Copy Video)",
            It => "Solo remux (copia video)",
            Es => "Solo remux (copiar video)",
            Fr => "Remux seul (copier la vidéo)",
            De => "Nur Remux (Video kopieren)",
            Zh => "仅重封装（复制视频）",
        },
        Msg::EncodeVideo => match lang {
            En => "Encode Video (AV1)",
            It => "Codifica video (AV1)",
            Es => "Codificar video (AV1)",
            Fr => "Encoder la vidéo (AV1)",
            De => "Video kodieren (AV1)",
            Zh => "编码视频（AV1）",
        },
        // ── Dolby Vision dialog ──────────────────────────────────────────────
        Msg::DvDialogTitle => match lang {
            En => "Dolby Vision Source",
            It => "Sorgente Dolby Vision",
            Es => "Fuente Dolby Vision",
            Fr => "Source Dolby Vision",
            De => "Dolby-Vision-Quelle",
            Zh => "杜比视界源",
        },
        Msg::DvDialogPrompt => match lang {
            En => "This file contains Dolby Vision. How should it be converted?",
            It => "Questo file contiene Dolby Vision. Come deve essere convertito?",
            Es => "Este archivo contiene Dolby Vision. ¿Cómo debe convertirse?",
            Fr => "Ce fichier contient du Dolby Vision. Comment le convertir ?",
            De => "Diese Datei enthält Dolby Vision. Wie soll sie konvertiert werden?",
            Zh => "此文件包含杜比视界。要如何转换？",
        },
        Msg::DvOptionKeep => match lang {
            En => "AV1 with Dolby Vision (profile 10)",
            It => "AV1 con Dolby Vision (profilo 10)",
            Es => "AV1 con Dolby Vision (perfil 10)",
            Fr => "AV1 avec Dolby Vision (profil 10)",
            De => "AV1 mit Dolby Vision (Profil 10)",
            Zh => "AV1 保留杜比视界（Profile 10）",
        },
        Msg::DvOptionKeepDesc => match lang {
            En => "Keeps the dynamic metadata in the AV1 stream",
            It => "Mantiene i metadati dinamici nel flusso AV1",
            Es => "Mantiene los metadatos dinámicos en el flujo AV1",
            Fr => "Conserve les métadonnées dynamiques dans le flux AV1",
            De => "Behält die dynamischen Metadaten im AV1-Stream",
            Zh => "在 AV1 流中保留动态元数据",
        },
        Msg::DvOptionHdr10 => match lang {
            En => "AV1 with true HDR10",
            It => "AV1 con vero HDR10",
            Es => "AV1 con HDR10 verdadero",
            Fr => "AV1 avec HDR10 véritable",
            De => "AV1 mit echtem HDR10",
            Zh => "AV1 转为真正的 HDR10",
        },
        Msg::DvOptionHdr10Desc => match lang {
            En => "Drops the DV layer, keeps HDR10 static metadata",
            It => "Rimuove il livello DV, mantiene i metadati statici HDR10",
            Es => "Elimina la capa DV, mantiene los metadatos estáticos HDR10",
            Fr => "Supprime la couche DV, conserve les métadonnées statiques HDR10",
            De => "Entfernt die DV-Ebene, behält statische HDR10-Metadaten",
            Zh => "移除 DV 层，保留 HDR10 静态元数据",
        },
        Msg::DvP5Warning => match lang {
            En => {
                "Profile 5 has no HDR10 base layer: keeping DV needs a DV-capable player; HDR10 tone-maps on the GPU (Vulkan)."
            }
            It => {
                "Il profilo 5 non ha un livello base HDR10: mantenere DV richiede un lettore compatibile DV; HDR10 usa tone mapping su GPU (Vulkan)."
            }
            Es => {
                "El perfil 5 no tiene capa base HDR10: mantener DV requiere un reproductor compatible con DV; HDR10 usa tone mapping en GPU (Vulkan)."
            }
            Fr => {
                "Le profil 5 n'a pas de couche de base HDR10 : garder le DV exige un lecteur compatible DV ; HDR10 applique un tone mapping GPU (Vulkan)."
            }
            De => {
                "Profil 5 hat keine HDR10-Basisebene: DV behalten erfordert einen DV-fähigen Player; HDR10 nutzt GPU-Tone-Mapping (Vulkan)."
            }
            Zh => {
                "Profile 5 没有 HDR10 基础层：保留 DV 需要支持 DV 的播放器；转 HDR10 将使用 GPU 色调映射（Vulkan）。"
            }
        },
        Msg::DvRecommended => match lang {
            En => "recommended",
            It => "consigliato",
            Es => "recomendado",
            Fr => "recommandé",
            De => "empfohlen",
            Zh => "推荐",
        },
        Msg::DvRequiresSvt => match lang {
            En => "Dolby Vision passthrough requires the SVT-AV1 encoder",
            It => "Il passthrough Dolby Vision richiede l'encoder SVT-AV1",
            Es => "El passthrough de Dolby Vision requiere el codificador SVT-AV1",
            Fr => "Le passthrough Dolby Vision nécessite l'encodeur SVT-AV1",
            De => "Dolby-Vision-Passthrough erfordert den SVT-AV1-Encoder",
            Zh => "杜比视界直通需要 SVT-AV1 编码器",
        },
        Msg::DvModeHelp => match lang {
            En => "DV Mode",
            It | Es => "Modo DV",
            Fr => "Mode DV",
            De => "DV-Modus",
            Zh => "DV 模式",
        },
        Msg::DvKeptTag => match lang {
            En => "kept",
            It => "mantenuto",
            Es => "mantenido",
            Fr => "conservé",
            De => "beibehalten",
            Zh => "保留",
        },
        Msg::DvConvertedTag => match lang {
            En => "to HDR10",
            It => "in HDR10",
            Es => "a HDR10",
            Fr => "vers HDR10",
            De => "zu HDR10",
            Zh => "转为 HDR10",
        },
        Msg::UseRecommended => match lang {
            En => "Use recommended",
            It => "Usa l'opzione consigliata",
            Es => "Usar la opción recomendada",
            Fr => "Utiliser la recommandation",
            De => "Empfehlung verwenden",
            Zh => "使用推荐设置",
        },

        Msg::VideoInfo => match lang {
            En => "Video Info",
            It => "Info video",
            Es => "Información del video",
            Fr => "Infos vidéo",
            De => "Video-Info",
            Zh => "视频信息",
        },
        Msg::DiscOperationRunning => match lang {
            En => "A disc operation is already running",
            It => "Un'operazione su disco è già in corso",
            Es => "Ya hay una operación de disco en curso",
            Fr => "Une opération sur disque est déjà en cours",
            De => "Es läuft bereits ein Disc-Vorgang",
            Zh => "已有光盘操作正在进行",
        },
        Msg::DetectingEncoder => match lang {
            En => "Detecting the AV1 encoder…",
            It => "Rilevamento del codificatore AV1…",
            Es => "Detectando el codificador AV1…",
            Fr => "Détection de l'encodeur AV1…",
            De => "AV1-Encoder wird erkannt…",
            Zh => "正在检测 AV1 编码器…",
        },
        Msg::ScrollDetails => match lang {
            En => "Scroll details",
            It => "Scorri dettagli",
            Es => "Desplazar detalles",
            Fr => "Faire défiler les détails",
            De => "Details scrollen",
            Zh => "滚动详情",
        },
        Msg::AudioTracks => match lang {
            En => "Audio Tracks",
            It => "Tracce audio",
            Es => "Pistas de audio",
            Fr => "Pistes audio",
            De => "Audiospuren",
            Zh => "音频轨道",
        },
        Msg::SubtitleTracks => match lang {
            En => "Subtitle Tracks",
            It => "Tracce sottotitoli",
            Es => "Pistas de subtítulos",
            Fr => "Pistes de sous-titres",
            De => "Untertitelspuren",
            Zh => "字幕轨道",
        },
        Msg::SpaceToToggle => match lang {
            En => "Space to toggle",
            It => "Spazio per attivare",
            Es => "Espacio para alternar",
            Fr => "Espace pour basculer",
            De => "Leertaste zum Umschalten",
            Zh => "空格切换",
        },
        Msg::ForcedTag => match lang {
            En => "Forced",
            It => "Forzato",
            Es => "Forzado",
            Fr => "Forcé",
            De => "Erzwungen",
            Zh => "强制",
        },
        Msg::Unknown => match lang {
            En => "Unknown",
            It => "Sconosciuto",
            Es => "Desconocido",
            Fr => "Inconnu",
            De => "Unbekannt",
            Zh => "未知",
        },

        // ── Queue ────────────────────────────────────────────────────────────
        Msg::AnalyzingFilesTitle => match lang {
            En => "Analyzing Files...",
            It => "Analisi file...",
            Es => "Analizando archivos...",
            Fr => "Analyse des fichiers...",
            De => "Dateien werden analysiert...",
            Zh => "正在分析文件...",
        },
        Msg::Encoding => match lang {
            En => "Encoding",
            It => "Codifica",
            Es => "Codificando",
            Fr => "Encodage",
            De => "Kodierung",
            Zh => "编码中",
        },
        Msg::ConversionQueue => match lang {
            En => "Conversion Queue",
            It => "Coda di conversione",
            Es => "Cola de conversión",
            Fr => "File de conversion",
            De => "Konvertierungswarteschlange",
            Zh => "转换队列",
        },
        Msg::Waiting => match lang {
            En => "Waiting...",
            It => "In attesa...",
            Es => "Esperando...",
            Fr => "En attente...",
            De => "Warten...",
            Zh => "等待中...",
        },
        Msg::Complete => match lang {
            En => "Complete!",
            It => "Completato!",
            Es => "¡Completado!",
            Fr => "Terminé !",
            De => "Fertig!",
            Zh => "完成！",
        },
        Msg::StatusAnalyzing => match lang {
            En => "Analyzing...",
            It => "Analisi...",
            Es => "Analizando...",
            Fr => "Analyse...",
            De => "Wird analysiert...",
            Zh => "分析中...",
        },
        Msg::StatusConfiguring => match lang {
            En => "Awaiting tracks",
            It => "In attesa delle tracce",
            Es => "Esperando pistas",
            Fr => "En attente des pistes",
            De => "Spurauswahl ausstehend",
            Zh => "等待选择轨道",
        },
        Msg::StatusReady => match lang {
            En => "Ready",
            It => "Pronto",
            Es => "Listo",
            Fr => "Prêt",
            De => "Bereit",
            Zh => "就绪",
        },
        Msg::StatusSearching => match lang {
            En => "Finding CRF...",
            It => "Ricerca del CRF...",
            Es => "Buscando CRF...",
            Fr => "Recherche du CRF...",
            De => "CRF wird gesucht...",
            Zh => "正在寻找 CRF...",
        },
        Msg::StatusVerifying => match lang {
            En => "Verifying quality...",
            It => "Verifica qualità...",
            Es => "Verificando calidad...",
            Fr => "Vérification de la qualité...",
            De => "Qualität wird geprüft...",
            Zh => "正在验证质量...",
        },
        Msg::StatusDone => match lang {
            En => "Done",
            It => "Fatto",
            Es => "Hecho",
            Fr => "Terminé",
            De => "Fertig",
            Zh => "完成",
        },
        Msg::Elapsed => match lang {
            En => "Elapsed",
            It => "Trascorso",
            Es => "Transcurrido",
            Fr => "Écoulé",
            De => "Verstrichen",
            Zh => "已用时",
        },
        Msg::Eta => match lang {
            En | Es | Fr => "ETA",
            It => "Stima",
            De => "Restzeit",
            Zh => "预计剩余",
        },
        Msg::Cancelled => match lang {
            En => "Cancelled",
            It => "Annullato",
            Es => "Cancelado",
            Fr => "Annulé",
            De => "Abgebrochen",
            Zh => "已取消",
        },
        Msg::Error => match lang {
            En | Es => "Error",
            It => "Errore",
            Fr => "Erreur",
            De => "Fehler",
            Zh => "错误",
        },

        // ── Finish ───────────────────────────────────────────────────────────
        Msg::ConversionComplete => match lang {
            En => "Conversion Complete!",
            It => "Conversione completata!",
            Es => "¡Conversión completada!",
            Fr => "Conversion terminée !",
            De => "Konvertierung abgeschlossen!",
            Zh => "转换完成！",
        },
        Msg::Success => match lang {
            En => "Success",
            It => "Successo",
            Es => "Éxito",
            Fr => "Réussi",
            De => "Erfolg",
            Zh => "成功",
        },
        Msg::QualityWarning => match lang {
            En => "Quality Warning",
            It => "Avviso qualità",
            Es => "Advertencia de calidad",
            Fr => "Avertissement de qualité",
            De => "Qualitätswarnung",
            Zh => "质量警告",
        },
        Msg::SourceLabel => match lang {
            En | Fr => "Source",
            It => "Sorgente",
            Es => "Origen",
            De => "Quelle",
            Zh => "源文件",
        },
        Msg::OutputLabel => match lang {
            En | It => "Output",
            Es => "Salida",
            Fr => "Sortie",
            De => "Ausgabe",
            Zh => "输出",
        },
        Msg::ReductionLabel => match lang {
            En => "Reduction",
            It => "Riduzione",
            Es => "Reducción",
            Fr => "Réduction",
            De => "Reduzierung",
            Zh => "减少",
        },
        Msg::SizeIncrease => match lang {
            En => "Size increase",
            It => "Aumento dimensioni",
            Es => "Aumento de tamaño",
            Fr => "Augmentation de taille",
            De => "Größenzunahme",
            Zh => "大小增加",
        },
        Msg::SourceFileDeleted => match lang {
            En => "Source file deleted",
            It => "File sorgente eliminato",
            Es => "Archivo de origen eliminado",
            Fr => "Fichier source supprimé",
            De => "Quelldatei gelöscht",
            Zh => "已删除源文件",
        },
        Msg::SourceKept => match lang {
            En => "Source kept",
            It => "Sorgente mantenuta",
            Es => "Origen conservado",
            Fr => "Source conservée",
            De => "Quelle behalten",
            Zh => "已保留源文件",
        },
        Msg::KeepDvConverted => match lang {
            En => "Dolby Vision was converted to HDR10",
            It => "Dolby Vision è stato convertito in HDR10",
            Es => "Dolby Vision se convirtió a HDR10",
            Fr => "Dolby Vision a été converti en HDR10",
            De => "Dolby Vision wurde in HDR10 umgewandelt",
            Zh => "Dolby Vision 已转换为 HDR10",
        },
        Msg::KeepAudioTranscoded => match lang {
            En => "audio was transcoded and VMAF does not verify it",
            It => "l'audio è stato ricodificato e VMAF non lo verifica",
            Es => "el audio se recodificó y VMAF no lo verifica",
            Fr => "l'audio a été réencodé et VMAF ne le vérifie pas",
            De => "Audio wurde neu kodiert und VMAF prüft es nicht",
            Zh => "音频已转码，VMAF 无法验证",
        },
        Msg::KeepSubtitleChanged => match lang {
            En => "a selected subtitle track was converted or left out",
            It => "una traccia di sottotitoli selezionata è stata convertita o esclusa",
            Es => "una pista de subtítulos seleccionada se convirtió o se omitió",
            Fr => "une piste de sous-titres sélectionnée a été convertie ou omise",
            De => "eine gewählte Untertitelspur wurde umgewandelt oder ausgelassen",
            Zh => "所选字幕轨道被转换或丢弃",
        },
        Msg::KeepDvProfile7 => match lang {
            En => "the Dolby Vision profile 7 enhancement layer is not carried over",
            It => "il livello di miglioramento Dolby Vision profilo 7 non viene trasferito",
            Es => "la capa de mejora de Dolby Vision perfil 7 no se conserva",
            Fr => "la couche d'amélioration Dolby Vision profil 7 n'est pas conservée",
            De => "die Dolby-Vision-Profil-7-Erweiterungsebene wird nicht übernommen",
            Zh => "Dolby Vision profile 7 增强层未保留",
        },
        Msg::KeepChromaOrBitDepth => match lang {
            En => "chroma or bit depth may be reduced by the 4:2:0 10-bit encode",
            It => "croma o profondità di bit possono essere ridotti dalla codifica 4:2:0 a 10 bit",
            Es => {
                "el croma o la profundidad de bits pueden reducirse con la codificación 4:2:0 de 10 bits"
            }
            Fr => {
                "la chroma ou la profondeur de bits peut être réduite par l'encodage 4:2:0 10 bits"
            }
            De => "Chroma oder Bittiefe können durch die 4:2:0-10-Bit-Kodierung verringert werden",
            Zh => "4:2:0 10 位编码可能降低色度或位深",
        },
        Msg::KeepStreamsUnchecked => match lang {
            En => "the source streams could not be checked",
            It => "i flussi della sorgente non sono stati verificati",
            Es => "no se pudieron comprobar las pistas del origen",
            Fr => "les flux de la source n'ont pas pu être vérifiés",
            De => "die Quellstreams konnten nicht geprüft werden",
            Zh => "无法检查源文件的流",
        },
        Msg::KeepExtraStreams => match lang {
            En => "the source has video or data streams the output does not carry",
            It => "la sorgente ha flussi video o dati che l'uscita non contiene",
            Es => "el origen tiene pistas de vídeo o datos que la salida no incluye",
            Fr => "la source a des flux vidéo ou de données absents de la sortie",
            De => "die Quelle hat Video- oder Datenstreams, die die Ausgabe nicht enthält",
            Zh => "源文件含有输出未包含的视频或数据流",
        },
        Msg::KeepAttachments => match lang {
            En => "cover art or attachments are not carried into the output",
            It => "copertine o allegati non vengono trasferiti nell'uscita",
            Es => "las carátulas o los adjuntos no se conservan en la salida",
            Fr => "les pochettes ou pièces jointes ne sont pas conservées dans la sortie",
            De => "Cover oder Anhänge werden nicht in die Ausgabe übernommen",
            Zh => "封面或附件未写入输出",
        },
        Msg::KeepCancelled => match lang {
            En => "cancellation was requested",
            It => "è stato richiesto l'annullamento",
            Es => "se solicitó la cancelación",
            Fr => "l'annulation a été demandée",
            De => "Abbruch wurde angefordert",
            Zh => "已请求取消",
        },
        Msg::KeepOutputChanged => match lang {
            En => "the encoded output changed before deletion",
            It => "l'uscita codificata è cambiata prima dell'eliminazione",
            Es => "la salida codificada cambió antes del borrado",
            Fr => "la sortie encodée a changé avant la suppression",
            De => "die kodierte Ausgabe hat sich vor dem Löschen geändert",
            Zh => "编码输出在删除前发生变化",
        },
        Msg::KeepFlushFailed => match lang {
            En => "the encoded output could not be flushed to disk",
            It => "l'uscita codificata non è stata scritta su disco",
            Es => "no se pudo volcar la salida codificada al disco",
            Fr => "la sortie encodée n'a pas pu être écrite sur le disque",
            De => "die kodierte Ausgabe konnte nicht auf die Festplatte geschrieben werden",
            Zh => "编码输出无法写入磁盘",
        },
        Msg::KeepSymlink => match lang {
            En => "the source is a symbolic link",
            It => "la sorgente è un collegamento simbolico",
            Es => "el origen es un enlace simbólico",
            Fr => "la source est un lien symbolique",
            De => "die Quelle ist eine symbolische Verknüpfung",
            Zh => "源文件是符号链接",
        },
        Msg::KeepSourceChanged => match lang {
            En => "the source changed while the job was running",
            It => "la sorgente è cambiata durante il lavoro",
            Es => "el origen cambió mientras se ejecutaba el trabajo",
            Fr => "la source a changé pendant le travail",
            De => "die Quelle hat sich während des Auftrags geändert",
            Zh => "任务运行期间源文件发生变化",
        },
        Msg::KeepDeleteFailed => match lang {
            En => "deleting the source failed",
            It => "l'eliminazione della sorgente non è riuscita",
            Es => "no se pudo borrar el origen",
            Fr => "la suppression de la source a échoué",
            De => "das Löschen der Quelle ist fehlgeschlagen",
            Zh => "删除源文件失败",
        },
        Msg::KeepLedgerUnwritable => match lang {
            En => "the deletion record could not be written",
            It => "non è stato possibile scrivere il registro delle eliminazioni",
            Es => "no se pudo escribir el registro de borrados",
            Fr => "le journal des suppressions n'a pas pu être écrit",
            De => "das Löschprotokoll konnte nicht geschrieben werden",
            Zh => "无法写入删除记录",
        },
        Msg::KeepPictureProcessed => match lang {
            En => "the output was cropped or deinterlaced",
            It => "l'uscita è stata ritagliata o deinterlacciata",
            Es => "la salida se recortó o se desentrelazó",
            Fr => "la sortie a été recadrée ou désentrelacée",
            De => "die Ausgabe wurde beschnitten oder deinterlaced",
            Zh => "输出已裁剪或去隔行",
        },
        Msg::KeepHdr10PlusDropped => match lang {
            En => "its HDR10+ dynamic metadata is not carried into the output",
            It => "i suoi metadati dinamici HDR10+ non vengono riportati nell'uscita",
            Es => "sus metadatos dinámicos HDR10+ no se trasladan a la salida",
            Fr => "ses métadonnées dynamiques HDR10+ ne sont pas reprises dans la sortie",
            De => "seine dynamischen HDR10+-Metadaten werden nicht in die Ausgabe übernommen",
            Zh => "其 HDR10+ 动态元数据未带入输出",
        },
        Msg::CfgDeleteHdr10PlusSource => match lang {
            En => "Delete HDR10+ sources",
            It => "Elimina sorgenti HDR10+",
            Es => "Eliminar orígenes HDR10+",
            Fr => "Supprimer les sources HDR10+",
            De => "HDR10+-Quellen löschen",
            Zh => "删除 HDR10+ 源文件",
        },
        Msg::DeleteHdr10PlusSourceWarning => match lang {
            En => {
                "The AV1 output does not carry the HDR10+ dynamic metadata. Deleting the source loses it for good."
            }
            It => {
                "L'uscita AV1 non contiene i metadati dinamici HDR10+. Eliminando la sorgente vanno persi per sempre."
            }
            Es => {
                "La salida AV1 no contiene los metadatos dinámicos HDR10+. Al eliminar el origen se pierden para siempre."
            }
            Fr => {
                "La sortie AV1 ne contient pas les métadonnées dynamiques HDR10+. Supprimer la source les perd définitivement."
            }
            De => {
                "Die AV1-Ausgabe enthält die dynamischen HDR10+-Metadaten nicht. Mit dem Löschen der Quelle gehen sie endgültig verloren."
            }
            Zh => "AV1 输出不包含 HDR10+ 动态元数据。删除源文件会使其永久丢失。",
        },
        Msg::Hdr10PlusDroppedHint => match lang {
            En => "HDR10+ dynamic metadata is not carried into the AV1 output.",
            It => "I metadati dinamici HDR10+ non vengono riportati nell'uscita AV1.",
            Es => "Los metadatos dinámicos HDR10+ no se trasladan a la salida AV1.",
            Fr => "Les métadonnées dynamiques HDR10+ ne sont pas reprises dans la sortie AV1.",
            De => "Die dynamischen HDR10+-Metadaten werden nicht in die AV1-Ausgabe übernommen.",
            Zh => "HDR10+ 动态元数据不会带入 AV1 输出。",
        },
        Msg::TimeLabel => match lang {
            En => "Time",
            It => "Tempo",
            Es => "Tiempo",
            Fr => "Temps",
            De => "Zeit",
            Zh => "用时",
        },
        Msg::ResultTitle => match lang {
            En => "Result",
            It => "Risultato",
            Es => "Resultado",
            Fr => "Résultat",
            De => "Ergebnis",
            Zh => "结果",
        },
        Msg::Summary => match lang {
            En => "Summary",
            It => "Riepilogo",
            Es => "Resumen",
            Fr => "Résumé",
            De => "Zusammenfassung",
            Zh => "摘要",
        },
        Msg::Results => match lang {
            En => "Results",
            It => "Risultati",
            Es => "Resultados",
            Fr => "Résultats",
            De => "Ergebnisse",
            Zh => "结果",
        },
        Msg::Converted => match lang {
            En => "Converted",
            It => "Convertiti",
            Es => "Convertidos",
            Fr => "Convertis",
            De => "Konvertiert",
            Zh => "已转换",
        },
        Msg::Skipped => match lang {
            En => "Skipped",
            It => "Saltati",
            Es => "Omitidos",
            Fr => "Ignorés",
            De => "Übersprungen",
            Zh => "已跳过",
        },
        Msg::Errors => match lang {
            En => "Errors",
            It => "Errori",
            Es => "Errores",
            Fr => "Erreurs",
            De => "Fehler",
            Zh => "错误",
        },
        Msg::TotalSpaceSaved => match lang {
            En => "Total space saved",
            It => "Spazio totale risparmiato",
            Es => "Espacio total ahorrado",
            Fr => "Espace total économisé",
            De => "Insgesamt gespart",
            Zh => "总共节省空间",
        },
        Msg::TotalSpaceIncreased => match lang {
            En => "Total size increase",
            It => "Aumento totale delle dimensioni",
            Es => "Aumento total de tamaño",
            Fr => "Augmentation totale de taille",
            De => "Gesamte Größenzunahme",
            Zh => "总大小增加",
        },
        Msg::TotalTime => match lang {
            En => "Total time",
            It => "Tempo totale",
            Es => "Tiempo total",
            Fr => "Temps total",
            De => "Gesamtzeit",
            Zh => "总用时",
        },
        Msg::ThresholdLabel => match lang {
            En => "threshold",
            It => "soglia",
            Es => "umbral",
            Fr => "seuil",
            De => "Schwelle",
            Zh => "阈值",
        },
        Msg::SourceDeletedTag => match lang {
            En => "source deleted",
            It => "sorgente eliminata",
            Es => "origen eliminado",
            Fr => "source supprimée",
            De => "Quelle gelöscht",
            Zh => "源文件已删除",
        },
        Msg::SourceKeptTag => match lang {
            En => "source kept",
            It => "sorgente mantenuta",
            Es => "origen conservado",
            Fr => "source conservée",
            De => "Quelle behalten",
            Zh => "源文件已保留",
        },

        // ── Quality descriptions ─────────────────────────────────────────────
        Msg::QualExcellent => match lang {
            En | Fr => "Excellent",
            It => "Eccellente",
            Es => "Excelente",
            De => "Ausgezeichnet",
            Zh => "优秀",
        },
        Msg::QualVeryGood => match lang {
            En => "Very Good",
            It => "Molto buono",
            Es => "Muy bueno",
            Fr => "Très bon",
            De => "Sehr gut",
            Zh => "很好",
        },
        Msg::QualGood => match lang {
            En => "Good",
            It => "Buono",
            Es => "Bueno",
            Fr => "Bon",
            De => "Gut",
            Zh => "良好",
        },
        Msg::QualFair => match lang {
            En => "Fair",
            It => "Discreto",
            Es => "Aceptable",
            Fr => "Correct",
            De => "Ausreichend",
            Zh => "一般",
        },
        Msg::QualPoor => match lang {
            En => "Poor",
            It => "Scarso",
            Es => "Pobre",
            Fr => "Médiocre",
            De => "Mangelhaft",
            Zh => "较差",
        },
        Msg::QualBad => match lang {
            En => "Bad",
            It => "Pessimo",
            Es => "Malo",
            Fr => "Mauvais",
            De => "Schlecht",
            Zh => "差",
        },

        // ── Confirm dialog ───────────────────────────────────────────────────
        Msg::CancelEncodingTitle => match lang {
            En => "Cancel Encoding",
            It => "Annulla codifica",
            Es => "Cancelar codificación",
            Fr => "Annuler l'encodage",
            De => "Kodierung abbrechen",
            Zh => "取消编码",
        },
        Msg::CancelEncodingPrompt => match lang {
            En => "Cancel the current encoding? Jobs waiting to encode are cancelled too.",
            It => {
                "Annullare la codifica in corso? Anche i file in attesa di codifica verranno annullati."
            }
            Es => {
                "¿Cancelar la codificación actual? Los trabajos en espera de codificación también se cancelan."
            }
            Fr => {
                "Annuler l'encodage en cours ? Les tâches en attente d'encodage sont aussi annulées."
            }
            De => "Laufende Kodierung abbrechen? Wartende Aufträge werden ebenfalls abgebrochen.",
            Zh => "取消当前编码？等待编码的任务也会被取消。",
        },
        Msg::CancelDiscTitle => match lang {
            En => "Cancel Disc Operation",
            It => "Annulla operazione disco",
            Es => "Cancelar operación de disco",
            Fr => "Annuler l'opération disque",
            De => "Disc-Vorgang abbrechen",
            Zh => "取消光盘操作",
        },
        Msg::CancelDiscPrompt => match lang {
            En => "Cancel the current disc scan or rip?",
            It => "Annullare la scansione o l'estrazione del disco in corso?",
            Es => "¿Cancelar el escaneo o la extracción del disco actual?",
            Fr => "Annuler l'analyse ou l'extraction du disque en cours ?",
            De => "Das laufende Lesen oder Auslesen der Disc abbrechen?",
            Zh => "取消当前的光盘扫描或翻录吗？",
        },
        Msg::ExitAppTitle => match lang {
            En => "Exit Application",
            It => "Esci dall'applicazione",
            Es => "Salir de la aplicación",
            Fr => "Quitter l'application",
            De => "Anwendung beenden",
            Zh => "退出应用程序",
        },
        Msg::ExitAppPrompt => match lang {
            En => "Files or track choices you have not confirmed will be lost. Exit anyway?",
            It => "I file o le tracce non confermati andranno persi. Uscire comunque?",
            Es => "Se perderán los archivos o pistas sin confirmar. ¿Salir de todos modos?",
            Fr => "Les fichiers ou pistes non confirmés seront perdus. Quitter quand même ?",
            De => "Nicht bestätigte Dateien oder Spuren gehen verloren. Trotzdem beenden?",
            Zh => "未确认的文件或轨道选择将丢失。仍要退出吗？",
        },
        Msg::WorkContinues => match lang {
            En => {
                "Work continues in the background. Run av1converter to see it, or av1converter --stop to stop it."
            }
            It => {
                "Il lavoro continua in background. Esegui av1converter per vederlo o av1converter --stop per fermarlo."
            }
            Es => {
                "El trabajo continúa en segundo plano. Ejecuta av1converter para verlo o av1converter --stop para detenerlo."
            }
            Fr => {
                "Le travail continue en arrière-plan. Lancez av1converter pour le voir ou av1converter --stop pour l’arrêter."
            }
            De => {
                "Die Arbeit läuft im Hintergrund weiter. av1converter zeigt sie an, av1converter --stop beendet sie."
            }
            Zh => "任务将在后台继续。运行 av1converter 查看，或运行 av1converter --stop 停止。",
        },
        Msg::FinishingRequests => match lang {
            En => {
                "Waiting for the daemon to accept your last changes. Press Ctrl+C to stop waiting."
            }
            It => {
                "In attesa che il daemon accetti le ultime modifiche. Premi Ctrl+C per non attendere."
            }
            Es => {
                "Esperando a que el daemon acepte los últimos cambios. Pulsa Ctrl+C para no esperar."
            }
            Fr => {
                "En attente de la prise en compte des derniers changements par le daemon. Ctrl+C pour ne plus attendre."
            }
            De => "Der Daemon übernimmt noch die letzten Änderungen. Strg+C beendet das Warten.",
            Zh => "正在等待守护进程接受最后的更改。按 Ctrl+C 停止等待。",
        },
        Msg::ExitAppAllPrompt => match lang {
            En => {
                "Unsaved settings and files or track choices you have not confirmed will be lost. Exit anyway?"
            }
            It => {
                "Le impostazioni non salvate e i file o le tracce non confermati andranno persi. Uscire comunque?"
            }
            Es => {
                "Se perderán los ajustes sin guardar y los archivos o pistas sin confirmar. ¿Salir de todos modos?"
            }
            Fr => {
                "Les paramètres non enregistrés et les fichiers ou pistes non confirmés seront perdus. Quitter quand même ?"
            }
            De => {
                "Ungespeicherte Einstellungen und nicht bestätigte Dateien oder Spuren gehen verloren. Trotzdem beenden?"
            }
            Zh => "未保存的设置以及未确认的文件或轨道选择将丢失。仍要退出吗？",
        },
        Msg::Retry => match lang {
            En => "Retry",
            It => "Riprova",
            Es => "Reintentar",
            Fr => "Réessayer",
            De => "Wiederholen",
            Zh => "重试",
        },
        Msg::RetryAll => match lang {
            En => "Retry all",
            It => "Riprova tutti",
            Es => "Reintentar todos",
            Fr => "Tout réessayer",
            De => "Alle wiederholen",
            Zh => "全部重试",
        },
        Msg::RetryRefused => match lang {
            En => "{n} file(s) could not be retried",
            It => "File che non è stato possibile riprovare: {n}",
            Es => "Archivos que no se pudieron reintentar: {n}",
            Fr => "Fichiers impossibles à relancer : {n}",
            De => "Nicht wiederholbare Dateien: {n}",
            Zh => "{n} 个文件无法重试",
        },
        Msg::ErrJobNotEncoding => match lang {
            En => "This file is not being encoded.",
            It => "Questo file non è in codifica.",
            Es => "Este archivo no se está codificando.",
            Fr => "Ce fichier n’est pas en cours d’encodage.",
            De => "Diese Datei wird nicht kodiert.",
            Zh => "该文件当前未在编码。",
        },
        Msg::SkipFile => match lang {
            En => "Skip current file",
            It => "Salta file corrente",
            Es => "Omitir archivo actual",
            Fr => "Ignorer le fichier en cours",
            De => "Aktuelle Datei überspringen",
            Zh => "跳过当前文件",
        },
        Msg::SkipFilePrompt => match lang {
            En => "Stop encoding {file}? The other files continue.",
            It => "Interrompere la codifica di {file}? Gli altri file continuano.",
            Es => "¿Detener la codificación de {file}? Los demás archivos continúan.",
            Fr => "Arrêter l’encodage de {file} ? Les autres fichiers continuent.",
            De => "Kodierung von {file} stoppen? Die anderen Dateien laufen weiter.",
            Zh => "停止编码 {file}？其他文件将继续。",
        },
        Msg::CopyPath => match lang {
            En => "Copy output path",
            It => "Copia percorso output",
            Es => "Copiar ruta de salida",
            Fr => "Copier le chemin de sortie",
            De => "Ausgabepfad kopieren",
            Zh => "复制输出路径",
        },
        Msg::PathCopied => match lang {
            En => "Output path copied",
            It => "Percorso output copiato",
            Es => "Ruta de salida copiada",
            Fr => "Chemin de sortie copié",
            De => "Ausgabepfad kopiert",
            Zh => "已复制输出路径",
        },
        Msg::FinishedWithErrors => match lang {
            En => "Finished with errors",
            It => "Completato con errori",
            Es => "Finalizado con errores",
            Fr => "Terminé avec des erreurs",
            De => "Mit Fehlern abgeschlossen",
            Zh => "已完成，但有错误",
        },
        Msg::ApplyRemainingPrompt => match lang {
            En => {
                "Use these choices for this file and {n} more, and queue them for encoding? Tracks are matched by position."
            }
            It => {
                "Usare queste scelte per questo file e altri {n} e metterli in coda? Le tracce sono abbinate per posizione."
            }
            Es => {
                "¿Usar estas opciones para este archivo y {n} más, y ponerlos en cola? Las pistas se asocian por posición."
            }
            Fr => {
                "Utiliser ces choix pour ce fichier et {n} autres, puis les mettre en file ? Les pistes sont associées par position."
            }
            De => {
                "Diese Auswahl für diese und {n} weitere Dateien verwenden und einreihen? Spuren werden nach Position zugeordnet."
            }
            Zh => "将这些选择用于此文件和另外 {n} 个文件并加入编码队列？轨道按位置匹配。",
        },
        Msg::ApplyRemainingDiffers => match lang {
            En => "Files with different tracks: {m}. Check them first.",
            It => "File con tracce diverse: {m}. Controllali prima.",
            Es => "Archivos con pistas distintas: {m}. Revísalos antes.",
            Fr => "Fichiers aux pistes différentes : {m}. Vérifiez-les d’abord.",
            De => "Dateien mit anderen Spuren: {m}. Bitte zuerst prüfen.",
            Zh => "轨道不同的文件：{m} 个。请先检查。",
        },
        Msg::ValueNone => match lang {
            En => "None",
            It => "Nessuno",
            Es => "Ninguno",
            Fr => "Aucun",
            De => "Keins",
            Zh => "无",
        },
        Msg::DescRateFactorAuto => match lang {
            En => {
                "Where automatic CRF starts searching for the highest value that meets the VMAF threshold."
            }
            It => {
                "Punto da cui il CRF automatico cerca il valore più alto che raggiunge la soglia VMAF."
            }
            Es => {
                "Punto desde el que el CRF automático busca el valor más alto que alcanza el umbral VMAF."
            }
            Fr => {
                "Point de départ du CRF automatique, qui cherche la valeur la plus haute atteignant le seuil VMAF."
            }
            De => {
                "Startpunkt, ab dem der automatische CRF den höchsten Wert sucht, der die VMAF-Schwelle erreicht."
            }
            Zh => "自动 CRF 从此值开始搜索达到 VMAF 阈值的最高值。",
        },
        Msg::ValueNotSet => match lang {
            En => "Not set",
            It => "Non impostata",
            Es => "Sin definir",
            Fr => "Non défini",
            De => "Nicht festgelegt",
            Zh => "未设置",
        },
        Msg::ValueUnrestricted => match lang {
            En => "Unrestricted",
            It => "Nessun limite",
            Es => "Sin límite",
            Fr => "Sans restriction",
            De => "Uneingeschränkt",
            Zh => "不限制",
        },
        Msg::ValueSystemTemp => match lang {
            En => "System temp folder",
            It => "Cartella temporanea di sistema",
            Es => "Carpeta temporal del sistema",
            Fr => "Dossier temporaire du système",
            De => "Temporärer Systemordner",
            Zh => "系统临时文件夹",
        },
        Msg::ValueAllTracks => match lang {
            En => "All tracks",
            It => "Tutte le tracce",
            Es => "Todas las pistas",
            Fr => "Toutes les pistes",
            De => "Alle Spuren",
            Zh => "所有轨道",
        },
        Msg::DescLanguage => match lang {
            En => "Language of the interface and daemon messages.",
            It => "Lingua dell’interfaccia e dei messaggi del daemon.",
            Es => "Idioma de la interfaz y de los mensajes del daemon.",
            Fr => "Langue de l’interface et des messages du daemon.",
            De => "Sprache der Oberfläche und der Daemon-Meldungen.",
            Zh => "界面和守护进程消息的语言。",
        },
        Msg::DescEncoder => match lang {
            En => "SVT-AV1 runs on the CPU. The others need a supported NVIDIA, Intel or AMD GPU.",
            It => {
                "SVT-AV1 usa la CPU. Gli altri richiedono una GPU NVIDIA, Intel o AMD supportata."
            }
            Es => "SVT-AV1 usa la CPU. Los demás necesitan una GPU NVIDIA, Intel o AMD compatible.",
            Fr => {
                "SVT-AV1 utilise le processeur. Les autres exigent un GPU NVIDIA, Intel ou AMD compatible."
            }
            De => {
                "SVT-AV1 läuft auf der CPU. Die anderen benötigen eine unterstützte GPU von NVIDIA, Intel oder AMD."
            }
            Zh => "SVT-AV1 在 CPU 上运行。其他编码器需要受支持的 NVIDIA、Intel 或 AMD GPU。",
        },
        Msg::DescBorders => match lang {
            En => "Corner style of panels and dialogs.",
            It => "Stile degli angoli di pannelli e finestre.",
            Es => "Estilo de las esquinas de paneles y diálogos.",
            Fr => "Style des coins des panneaux et des dialogues.",
            De => "Eckenform von Bereichen und Dialogen.",
            Zh => "面板和对话框的边角样式。",
        },
        Msg::DescSvtPreset => match lang {
            En => "0 is slowest and compresses best; 13 is fastest. Default: 4.",
            It => "0 è il più lento e comprime meglio; 13 è il più veloce. Predefinito: 4.",
            Es => {
                "0 es el más lento y el que mejor comprime; 13 es el más rápido. Predeterminado: 4."
            }
            Fr => {
                "0 est le plus lent et compresse le mieux ; 13 est le plus rapide. Par défaut : 4."
            }
            De => {
                "0 ist am langsamsten und komprimiert am besten; 13 ist am schnellsten. Standard: 4."
            }
            Zh => "0 最慢，压缩效果最好；13 最快。默认值：4。",
        },
        Msg::DescNvencPreset => match lang {
            En => "p1 is fastest; p7 is slowest and gives the best quality. Default: p4.",
            It => {
                "p1 è il più veloce; p7 è il più lento e offre la qualità migliore. Predefinito: p4."
            }
            Es => {
                "p1 es el más rápido; p7 es el más lento y ofrece la mejor calidad. Predeterminado: p4."
            }
            Fr => {
                "p1 est le plus rapide ; p7 est le plus lent et offre la meilleure qualité. Par défaut : p4."
            }
            De => {
                "p1 ist am schnellsten; p7 ist am langsamsten und liefert die beste Qualität. Standard: p4."
            }
            Zh => "p1 最快；p7 最慢，质量最好。默认值：p4。",
        },
        Msg::DescQualityPreset => match lang {
            En => {
                "Higher quality makes larger files. Custom lets you set each resolution yourself."
            }
            It => {
                "Una qualità più alta produce file più grandi. Con Personalizzato imposti tu ogni risoluzione."
            }
            Es => {
                "Más calidad produce archivos más grandes. Con Personalizado ajustas tú cada resolución."
            }
            Fr => {
                "Une qualité supérieure produit des fichiers plus gros. Personnalisé permet de régler chaque résolution."
            }
            De => {
                "Höhere Qualität ergibt größere Dateien. Mit Benutzerdefiniert legen Sie jede Auflösung selbst fest."
            }
            Zh => "质量越高，文件越大。选择自定义可自行设置每种分辨率。",
        },
        Msg::DescVmafEnabled => match lang {
            En => {
                "Compare each output with its source after encoding. Needed for automatic CRF and source deletion."
            }
            It => {
                "Confronta ogni output con la sorgente dopo la codifica. Serve per il CRF automatico e per eliminare le sorgenti."
            }
            Es => {
                "Compara cada salida con su origen tras codificar. Necesario para el CRF automático y para eliminar orígenes."
            }
            Fr => {
                "Compare chaque sortie à sa source après l’encodage. Nécessaire au CRF automatique et à la suppression des sources."
            }
            De => {
                "Vergleicht jede Ausgabe nach dem Kodieren mit der Quelle. Nötig für automatischen CRF und das Löschen von Quellen."
            }
            Zh => "编码后将每个输出与源文件比较。自动 CRF 和删除源文件需要此项。",
        },
        Msg::DescVmafThreshold => match lang {
            En => {
                "Minimum score, from 0 to 100, for both the average and the worst sampled frame. Default: 90."
            }
            It => {
                "Punteggio minimo, da 0 a 100, sia per la media sia per il peggior fotogramma campionato. Predefinito: 90."
            }
            Es => {
                "Puntuación mínima, de 0 a 100, tanto para la media como para el peor fotograma muestreado. Predeterminado: 90."
            }
            Fr => {
                "Score minimal, de 0 à 100, pour la moyenne comme pour la pire image échantillonnée. Par défaut : 90."
            }
            De => {
                "Mindestwert von 0 bis 100, sowohl für den Durchschnitt als auch für das schlechteste geprüfte Bild. Standard: 90."
            }
            Zh => "最低分数（0 到 100），平均值和最差的采样帧都必须达到。默认值：90。",
        },
        Msg::DescRateFactor => match lang {
            En => "Lower values give better quality and larger files.",
            It => "Valori più bassi danno qualità migliore e file più grandi.",
            Es => "Los valores más bajos dan mejor calidad y archivos más grandes.",
            Fr => {
                "Des valeurs plus basses donnent une meilleure qualité et des fichiers plus gros."
            }
            De => "Niedrigere Werte ergeben bessere Qualität und größere Dateien.",
            Zh => "数值越低，质量越好，文件越大。",
        },
        Msg::DescFilmGrain => match lang {
            En => "Strength of recreated film grain, from 0 (off) to 50.",
            It => "Intensità della grana pellicola ricreata, da 0 (disattivata) a 50.",
            Es => "Intensidad del grano de película recreado, de 0 (desactivado) a 50.",
            Fr => "Intensité du grain de film recréé, de 0 (désactivé) à 50.",
            De => "Stärke des nachgebildeten Filmkorns, von 0 (aus) bis 50.",
            Zh => "重建胶片颗粒的强度，从 0（关闭）到 50。",
        },
        Msg::DescOutputSuffix => match lang {
            En => "Added to the end of output filenames.",
            It => "Aggiunto alla fine dei nomi dei file di output.",
            Es => "Se añade al final de los nombres de los archivos de salida.",
            Fr => "Ajouté à la fin des noms des fichiers de sortie.",
            De => "Wird an die Namen der Ausgabedateien angehängt.",
            Zh => "添加到输出文件名的末尾。",
        },
        Msg::DescOutputContainer => match lang {
            En => "File format of new outputs.",
            It => "Formato dei nuovi file di output.",
            Es => "Formato de los nuevos archivos de salida.",
            Fr => "Format des nouveaux fichiers de sortie.",
            De => "Dateiformat neuer Ausgaben.",
            Zh => "新输出文件的格式。",
        },
        Msg::DescSameDirectory => match lang {
            En => "Save each output next to its source. When off, use the output directory.",
            It => {
                "Salva ogni output accanto alla sorgente. Se disattivato, usa la cartella di output."
            }
            Es => {
                "Guarda cada salida junto a su origen. Si está desactivado, usa la carpeta de salida."
            }
            Fr => {
                "Enregistre chaque sortie à côté de sa source. Sinon, utilise le dossier de sortie."
            }
            De => {
                "Speichert jede Ausgabe neben der Quelle. Wenn aus, wird der Ausgabeordner verwendet."
            }
            Zh => "将每个输出保存在源文件旁。关闭时使用输出目录。",
        },
        Msg::DescOutputDirectory => match lang {
            En => {
                "Existing folder for outputs when they are not saved next to the source. Disc rips always use it."
            }
            It => {
                "Cartella esistente per gli output non salvati accanto alla sorgente. Le estrazioni da disco la usano sempre."
            }
            Es => {
                "Carpeta existente para las salidas que no se guardan junto al origen. Las extracciones de disco siempre la usan."
            }
            Fr => {
                "Dossier existant pour les sorties non enregistrées à côté de la source. Les extractions de disque l’utilisent toujours."
            }
            De => {
                "Vorhandener Ordner für Ausgaben, die nicht neben der Quelle gespeichert werden. Disc-Rips verwenden ihn immer."
            }
            Zh => "输出不保存在源文件旁时使用的现有文件夹。光盘提取始终使用它。",
        },
        Msg::DescTrackLanguages => match lang {
            En => {
                "Language codes separated by commas, for example eng, ita. Matching tracks are selected."
            }
            It => {
                "Codici lingua separati da virgole, ad esempio eng, ita. Le tracce corrispondenti vengono selezionate."
            }
            Es => {
                "Códigos de idioma separados por comas, por ejemplo eng, ita. Se seleccionan las pistas que coinciden."
            }
            Fr => {
                "Codes de langue séparés par des virgules, par exemple eng, ita. Les pistes correspondantes sont sélectionnées."
            }
            De => {
                "Durch Kommas getrennte Sprachcodes, zum Beispiel eng, ita. Passende Spuren werden ausgewählt."
            }
            Zh => "以逗号分隔的语言代码，例如 eng, ita。匹配的轨道会被选中。",
        },
        Msg::DescSelectAllFallback => match lang {
            En => {
                "When no track matches, select them all. When off, keep the first audio track and no subtitles."
            }
            It => {
                "Se nessuna traccia corrisponde, le seleziona tutte. Se disattivato, tiene la prima traccia audio e nessun sottotitolo."
            }
            Es => {
                "Si no coincide ninguna pista, las selecciona todas. Si está desactivado, conserva la primera pista de audio y ningún subtítulo."
            }
            Fr => {
                "Si aucune piste ne correspond, les sélectionne toutes. Sinon, garde la première piste audio et aucun sous-titre."
            }
            De => {
                "Passt keine Spur, werden alle ausgewählt. Wenn aus, bleiben die erste Audiospur und keine Untertitel."
            }
            Zh => "没有匹配的轨道时全部选中。关闭时保留第一条音频轨道，不保留字幕。",
        },
        Msg::DescAudioMode => match lang {
            En => "What new files start with. You can change it for each track.",
            It => "L’impostazione iniziale dei nuovi file. Puoi cambiarla per ogni traccia.",
            Es => "El ajuste inicial de los archivos nuevos. Puedes cambiarlo en cada pista.",
            Fr => {
                "Le réglage initial des nouveaux fichiers. Vous pouvez le changer pour chaque piste."
            }
            De => "Die Anfangseinstellung neuer Dateien. Sie können sie für jede Spur ändern.",
            Zh => "新文件的初始设置。可以为每条轨道单独更改。",
        },
        Msg::DescOpusBitrate => match lang {
            En => "Stereo uses twice this value and 5.1 six times. Default: 64.",
            It => "Lo stereo usa il doppio di questo valore e il 5.1 sei volte. Predefinito: 64.",
            Es => "El estéreo usa el doble de este valor y el 5.1 seis veces. Predeterminado: 64.",
            Fr => "La stéréo utilise deux fois cette valeur et le 5.1 six fois. Par défaut : 64.",
            De => "Stereo verwendet das Doppelte dieses Werts, 5.1 das Sechsfache. Standard: 64.",
            Zh => "立体声使用此值的两倍，5.1 使用六倍。默认值：64。",
        },
        Msg::DescSkipOpus => match lang {
            En => "Copy Opus tracks instead of encoding them again.",
            It => "Copia le tracce Opus invece di ricodificarle.",
            Es => "Copia las pistas Opus en lugar de volver a codificarlas.",
            Fr => "Copie les pistes Opus au lieu de les réencoder.",
            De => "Kopiert Opus-Spuren, statt sie erneut zu kodieren.",
            Zh => "复制 Opus 轨道，而不是重新编码。",
        },
        Msg::DescCrop => match lang {
            En => "Detect black bars and remove them.",
            It => "Rileva le bande nere e le rimuove.",
            Es => "Detecta las bandas negras y las elimina.",
            Fr => "Détecte les bandes noires et les supprime.",
            De => "Erkennt schwarze Balken und entfernt sie.",
            Zh => "检测并移除黑边。",
        },
        Msg::DescDeinterlace => match lang {
            En => "Detect interlaced video, common on DVDs, and convert it to full frames.",
            It => {
                "Rileva il video interlacciato, comune nei DVD, e lo converte in fotogrammi interi."
            }
            Es => {
                "Detecta el vídeo entrelazado, común en los DVD, y lo convierte en fotogramas completos."
            }
            Fr => {
                "Détecte la vidéo entrelacée, courante sur les DVD, et la convertit en images complètes."
            }
            De => "Erkennt Halbbildvideo, wie auf DVDs üblich, und wandelt es in Vollbilder um.",
            Zh => "检测 DVD 上常见的隔行视频，并转换为完整帧。",
        },
        Msg::DescDiscRipsOnly => match lang {
            En => "Leave files you add yourself uncropped and interlaced.",
            It => "I file che aggiungi tu non vengono ritagliati né deinterlacciati.",
            Es => "Los archivos que añades tú no se recortan ni se desentrelazan.",
            Fr => "Les fichiers que vous ajoutez ne sont ni recadrés ni désentrelacés.",
            De => "Selbst hinzugefügte Dateien werden weder beschnitten noch deinterlaced.",
            Zh => "您自行添加的文件不会被裁剪或去隔行。",
        },
        Msg::DescBindAddress => match lang {
            En => "Address the daemon listens on. 127.0.0.1 allows only this computer.",
            It => "Indirizzo su cui ascolta il daemon. 127.0.0.1 consente solo questo computer.",
            Es => "Dirección en la que escucha el daemon. 127.0.0.1 solo permite este equipo.",
            Fr => "Adresse sur laquelle le daemon écoute. 127.0.0.1 n’autorise que cet ordinateur.",
            De => "Adresse, auf der der Daemon lauscht. 127.0.0.1 erlaubt nur diesen Computer.",
            Zh => "守护进程监听的地址。127.0.0.1 仅允许本机访问。",
        },
        Msg::DescPort => match lang {
            En => "Port the daemon listens on. Default: 8399.",
            It => "Porta su cui ascolta il daemon. Predefinita: 8399.",
            Es => "Puerto en el que escucha el daemon. Predeterminado: 8399.",
            Fr => "Port sur lequel le daemon écoute. Par défaut : 8399.",
            De => "Port, auf dem der Daemon lauscht. Standard: 8399.",
            Zh => "守护进程监听的端口。默认值：8399。",
        },
        Msg::DescBrowseRoot => match lang {
            En => {
                "Only files in this folder can be browsed or converted. Required for network access."
            }
            It => {
                "Solo i file in questa cartella possono essere sfogliati o convertiti. Obbligatoria per l’accesso dalla rete."
            }
            Es => {
                "Solo se pueden explorar o convertir los archivos de esta carpeta. Obligatoria para el acceso por red."
            }
            Fr => {
                "Seuls les fichiers de ce dossier peuvent être parcourus ou convertis. Obligatoire pour l’accès réseau."
            }
            De => {
                "Nur Dateien in diesem Ordner können durchsucht oder konvertiert werden. Für Netzwerkzugriff erforderlich."
            }
            Zh => "只能浏览或转换此文件夹中的文件。网络访问时必填。",
        },
        Msg::DescAccessToken => match lang {
            En => {
                "Password clients use to connect to the daemon. Created automatically. Leave blank to keep the current one."
            }
            It => {
                "Password con cui i client si collegano al daemon. Creata automaticamente. Lascia vuoto per mantenere quella attuale."
            }
            Es => {
                "Contraseña con la que los clientes se conectan al daemon. Se crea automáticamente. Déjala en blanco para conservar la actual."
            }
            Fr => {
                "Mot de passe utilisé par les clients pour se connecter au daemon. Créé automatiquement. Laissez vide pour garder l’actuel."
            }
            De => {
                "Passwort, mit dem sich Clients beim Daemon anmelden. Wird automatisch erstellt. Leer lassen, um das aktuelle zu behalten."
            }
            Zh => "客户端连接守护进程时使用的密码。自动创建。留空则保留当前密码。",
        },
        Msg::InsecureLanWarning => match lang {
            En => {
                "When on with a network bind address, other devices can reach the daemon and the access token travels unencrypted."
            }
            It => {
                "Se attivo con un indirizzo di ascolto di rete, altri dispositivi possono raggiungere il daemon e il token di accesso viaggia in chiaro."
            }
            Es => {
                "Si está activado con una dirección de escucha de red, otros dispositivos pueden acceder al daemon y el token de acceso viaja sin cifrar."
            }
            Fr => {
                "Si activé avec une adresse d’écoute réseau, d’autres appareils peuvent atteindre le daemon et le jeton d’accès circule en clair."
            }
            De => {
                "Wenn aktiv und an eine Netzwerkadresse gebunden, können andere Geräte den Daemon erreichen, und das Zugriffstoken wird unverschlüsselt übertragen."
            }
            Zh => "启用并绑定网络地址后，其他设备可以访问守护进程，且访问令牌以明文传输。",
        },
        Msg::DescBehindProxy => match lang {
            En => {
                "Turn on when a reverse proxy on this computer forwards to the daemon. Every client then counts as remote, so the Daemon and Disc settings become read-only here too. To turn it off, stop the daemon and edit config.toml."
            }
            It => {
                "Attiva se un reverse proxy su questo computer inoltra al daemon. Ogni client conta allora come remoto, quindi le impostazioni Daemon e Disco diventano di sola lettura anche qui. Per disattivarlo, ferma il daemon e modifica config.toml."
            }
            Es => {
                "Actívalo si un proxy inverso en este equipo reenvía al daemon. Todos los clientes cuentan entonces como remotos, así que los ajustes de Daemon y Disco pasan a ser de solo lectura también aquí. Para desactivarlo, detén el daemon y edita config.toml."
            }
            Fr => {
                "À activer si un reverse proxy sur cet ordinateur redirige vers le daemon. Tous les clients comptent alors comme distants : les paramètres Daemon et Disque passent en lecture seule ici aussi. Pour désactiver, arrêtez le daemon et modifiez config.toml."
            }
            De => {
                "Aktivieren, wenn ein Reverse-Proxy auf diesem Computer an den Daemon weiterleitet. Alle Clients gelten dann als entfernt, daher sind die Einstellungen unter Daemon und Disc auch hier schreibgeschützt. Zum Ausschalten den Daemon stoppen und config.toml bearbeiten."
            }
            Zh => {
                "当本机上的反向代理转发到守护进程时启用。此后所有客户端都视为远程，因此这里的守护进程和光盘设置也会变为只读。要关闭它，请停止守护进程并编辑 config.toml。"
            }
        },
        Msg::DescMakemkvconPath => match lang {
            En => "Location of makemkvcon. Leave blank to find it automatically.",
            It => "Posizione di makemkvcon. Lascia vuoto per trovarlo automaticamente.",
            Es => "Ubicación de makemkvcon. Déjalo en blanco para encontrarlo automáticamente.",
            Fr => "Emplacement de makemkvcon. Laissez vide pour le trouver automatiquement.",
            De => "Speicherort von makemkvcon. Leer lassen, um ihn automatisch zu finden.",
            Zh => "makemkvcon 的位置。留空则自动查找。",
        },
        Msg::DescStagingDirectory => match lang {
            En => "Where ripped titles wait to be encoded.",
            It => "Dove i titoli estratti attendono la codifica.",
            Es => "Donde los títulos extraídos esperan a ser codificados.",
            Fr => "Où les titres extraits attendent d’être encodés.",
            De => "Hier warten ausgelesene Titel auf die Kodierung.",
            Zh => "提取的标题在此等待编码。",
        },
        Msg::EditValue => match lang {
            En => "Type value",
            It => "Digita valore",
            Es => "Escribir valor",
            Fr => "Saisir la valeur",
            De => "Wert eingeben",
            Zh => "输入数值",
        },
        Msg::InvalidNumber => match lang {
            En => "Enter a number from {min} to {max}",
            It => "Inserisci un numero da {min} a {max}",
            Es => "Introduce un número entre {min} y {max}",
            Fr => "Saisissez un nombre compris entre {min} et {max}",
            De => "Geben Sie eine Zahl von {min} bis {max} ein",
            Zh => "请输入 {min} 到 {max} 之间的数字",
        },
        Msg::InvalidWholeNumber => match lang {
            En => "Enter a whole number from {min} to {max}",
            It => "Inserisci un numero intero da {min} a {max}",
            Es => "Introduce un número entero entre {min} y {max}",
            Fr => "Saisissez un nombre entier compris entre {min} et {max}",
            De => "Geben Sie eine ganze Zahl von {min} bis {max} ein",
            Zh => "请输入 {min} 到 {max} 之间的整数",
        },
        Msg::PreviousSection => match lang {
            En => "Previous section",
            It => "Sezione precedente",
            Es => "Sección anterior",
            Fr => "Section précédente",
            De => "Vorheriger Abschnitt",
            Zh => "上一部分",
        },
        Msg::NextSection => match lang {
            En => "Next section",
            It => "Sezione successiva",
            Es => "Sección siguiente",
            Fr => "Section suivante",
            De => "Nächster Abschnitt",
            Zh => "下一部分",
        },
        Msg::ShowHidden => match lang {
            En => "Show hidden",
            It => "Mostra nascosti",
            Es => "Mostrar ocultos",
            Fr => "Afficher les masqués",
            De => "Versteckte zeigen",
            Zh => "显示隐藏项",
        },
        Msg::HideHidden => match lang {
            En => "Hide hidden",
            It => "Nascondi nascosti",
            Es => "Ocultar ocultos",
            Fr => "Masquer les masqués",
            De => "Versteckte ausblenden",
            Zh => "隐藏隐藏项",
        },
        Msg::Search => match lang {
            En => "Search",
            It => "Cerca",
            Es => "Buscar",
            Fr => "Rechercher",
            De => "Suchen",
            Zh => "搜索",
        },
        Msg::RemoveFromList => match lang {
            En => "Remove from list",
            It => "Togli dall’elenco",
            Es => "Quitar de la lista",
            Fr => "Retirer de la liste",
            De => "Aus der Liste entfernen",
            Zh => "从列表中移除",
        },
        Msg::Help => match lang {
            En => "Help",
            It => "Aiuto",
            Es => "Ayuda",
            Fr => "Aide",
            De => "Hilfe",
            Zh => "帮助",
        },
        Msg::HelpShiftNote => match lang {
            En => "Capital letters need Shift.",
            It => "Le maiuscole richiedono Maiusc.",
            Es => "Las mayúsculas requieren Mayús.",
            Fr => "Les majuscules nécessitent Maj.",
            De => "Großbuchstaben mit Umschalt eingeben.",
            Zh => "大写字母需按住 Shift。",
        },
        Msg::FirstLast => match lang {
            En => "First / last",
            It => "Primo / ultimo",
            Es => "Primero / último",
            Fr => "Premier / dernier",
            De => "Erste / letzte Zeile",
            Zh => "第一项 / 最后一项",
        },
        Msg::TenRows => match lang {
            En => "Move 10 rows",
            It => "Sposta di 10 righe",
            Es => "Mover 10 filas",
            Fr => "Avancer de 10 lignes",
            De => "10 Zeilen weiter",
            Zh => "移动 10 行",
        },
        Msg::ExitAppUnsavedPrompt => match lang {
            En => "Unsaved settings will be lost. Exit anyway?",
            It => "Le impostazioni non salvate andranno perse. Uscire comunque?",
            Es => "Los ajustes sin guardar se perderán. ¿Salir de todos modos?",
            Fr => "Les paramètres non enregistrés seront perdus. Quitter quand même ?",
            De => "Ungespeicherte Einstellungen gehen verloren. Trotzdem beenden?",
            Zh => "未保存的设置将丢失。仍要退出吗？",
        },
        Msg::DiscardConfigTitle => match lang {
            En => "Discard Changes",
            It => "Annulla modifiche",
            Es => "Descartar cambios",
            Fr => "Annuler les modifications",
            De => "Änderungen verwerfen",
            Zh => "放弃更改",
        },
        Msg::DiscardConfigPrompt => match lang {
            En => "You have unsaved changes. Discard them and return home?",
            It => "Ci sono modifiche non salvate. Vuoi scartarle e tornare al menu principale?",
            Es => "Hay cambios sin guardar. ¿Descartarlos y volver al inicio?",
            Fr => {
                "Des modifications ne sont pas enregistrées. Les annuler et revenir à l'accueil ?"
            }
            De => "Es gibt ungespeicherte Änderungen. Verwerfen und zum Hauptmenü zurückkehren?",
            Zh => "有未保存的更改。是否放弃并返回主页？",
        },
        Msg::CancelAnalysisTitle => match lang {
            En => "Cancel Analysis",
            It => "Annulla analisi",
            Es => "Cancelar análisis",
            Fr => "Annuler l'analyse",
            De => "Analyse abbrechen",
            Zh => "取消分析",
        },
        Msg::CancelAnalysisPrompt => match lang {
            En => "Cancel the remaining file analysis?",
            It => "Annullare l'analisi dei file rimanenti?",
            Es => "¿Cancelar el análisis de los archivos restantes?",
            Fr => "Annuler l'analyse des fichiers restants ?",
            De => "Die Analyse der übrigen Dateien abbrechen?",
            Zh => "取消其余文件的分析吗？",
        },
        Msg::FinishResetPrompt => match lang {
            En => "Clear the queue and return to the home screen?",
            It => "Svuotare la coda e tornare alla schermata iniziale?",
            Es => "¿Vaciar la cola y volver a la pantalla de inicio?",
            Fr => "Vider la file et revenir à l'écran d'accueil ?",
            De => "Warteschlange leeren und zum Startbildschirm zurückkehren?",
            Zh => "清空队列并返回主屏幕？",
        },
        Msg::Yes => match lang {
            En => "Yes",
            It => "Sì",
            Es => "Sí",
            Fr => "Oui",
            De => "Ja",
            Zh => "是",
        },
        Msg::No => match lang {
            En | It | Es => "No",
            Fr => "Non",
            De => "Nein",
            Zh => "否",
        },

        // ── Config screen ────────────────────────────────────────────────────
        Msg::Settings => match lang {
            En => "Settings",
            It => "Impostazioni",
            Es => "Ajustes",
            Fr => "Paramètres",
            De => "Einstellungen",
            Zh => "设置",
        },
        Msg::SavedExclaim => match lang {
            En => "Saved!",
            It => "Salvato!",
            Es => "¡Guardado!",
            Fr => "Enregistré !",
            De => "Gespeichert!",
            Zh => "已保存！",
        },
        Msg::UnsavedChanges => match lang {
            En => "Unsaved changes",
            It => "Modifiche non salvate",
            Es => "Cambios sin guardar",
            Fr => "Modifications non enregistrées",
            De => "Ungespeicherte Änderungen",
            Zh => "未保存的更改",
        },
        Msg::InvalidAddress => match lang {
            En => "Enter a valid IP address",
            It => "Inserisci un indirizzo IP valido",
            Es => "Introduce una dirección IP válida",
            Fr => "Saisissez une adresse IP valide",
            De => "Geben Sie eine gültige IP-Adresse ein",
            Zh => "请输入有效的 IP 地址",
        },
        Msg::InvalidPort => match lang {
            En => "Enter a port from 1 to 65535",
            It => "Inserisci una porta da 1 a 65535",
            Es => "Introduce un puerto entre 1 y 65535",
            Fr => "Saisissez un port compris entre 1 et 65535",
            De => "Geben Sie einen Port von 1 bis 65535 ein",
            Zh => "请输入 1 到 65535 之间的端口",
        },
        Msg::InvalidContainer => match lang {
            En => "Container must be mkv, mp4 or webm",
            It => "Il contenitore deve essere mkv, mp4 o webm",
            Es => "El contenedor debe ser mkv, mp4 o webm",
            Fr => "Le conteneur doit être mkv, mp4 ou webm",
            De => "Der Container muss mkv, mp4 oder webm sein",
            Zh => "容器必须是 mkv、mp4 或 webm",
        },
        Msg::InvalidAuthToken => match lang {
            En => "Access token must use printable ASCII characters and no spaces",
            It => "Il token di accesso deve usare caratteri ASCII stampabili, senza spazi",
            Es => "El token de acceso debe usar caracteres ASCII imprimibles, sin espacios",
            Fr => "Le jeton d'accès doit utiliser des caractères ASCII imprimables, sans espaces",
            De => "Das Zugriffstoken darf nur druckbare ASCII-Zeichen ohne Leerzeichen enthalten",
            Zh => "访问令牌只能使用可打印的 ASCII 字符，且不能包含空格",
        },
        Msg::OutputDirectoryMissing => match lang {
            En => {
                "Saved, but the output directory does not exist: encodes and disc rips that write there will fail until it is created or changed"
            }
            It => {
                "Salvato, ma la cartella di output non esiste: le codifiche e le estrazioni dei dischi che scrivono lì falliranno finché non viene creata o cambiata"
            }
            Es => {
                "Guardado, pero la carpeta de salida no existe: las codificaciones y las extracciones de discos que escriben allí fallarán hasta que se cree o se cambie"
            }
            Fr => {
                "Enregistré, mais le dossier de sortie n'existe pas : les encodages et les extractions de disques qui y écrivent échoueront tant qu'il n'est pas créé ou modifié"
            }
            De => {
                "Gespeichert, aber der Ausgabeordner existiert nicht: Kodierungen und ausgelesene Discs, die dorthin geschrieben werden, schlagen fehl, bis er angelegt oder geändert wird"
            }
            Zh => {
                "已保存，但输出目录不存在：在创建或更改该目录之前，写入该目录的编码和光盘翻录将会失败"
            }
        },
        Msg::OutputDirectoryInvalid => match lang {
            En => "Output directory must be an existing directory",
            It => "La cartella di output deve essere una cartella esistente",
            Es => "La carpeta de salida debe ser una carpeta existente",
            Fr => "Le dossier de sortie doit être un dossier existant",
            De => "Der Ausgabeordner muss ein vorhandener Ordner sein",
            Zh => "输出目录必须是已存在的目录",
        },
        Msg::QueueUnreadable => match lang {
            En => "The saved queue could not be read; its contents were kept in {path}",
            It => "Impossibile leggere la coda salvata; il contenuto è stato conservato in {path}",
            Es => "No se pudo leer la cola guardada; su contenido se conservó en {path}",
            Fr => "Impossible de lire la file enregistrée ; son contenu a été conservé dans {path}",
            De => {
                "Die gespeicherte Warteschlange war nicht lesbar; ihr Inhalt wurde in {path} aufbewahrt"
            }
            Zh => "无法读取已保存的队列；其内容已保留在 {path}",
        },
        Msg::BrowseRootRequired => match lang {
            En => {
                "A daemon browse root (daemon.browse_root) is required when binding outside loopback"
            }
            It => {
                "Serve una cartella base daemon (daemon.browse_root) per un bind fuori dal loopback"
            }
            Es => {
                "Se necesita una carpeta base del daemon (daemon.browse_root) para un bind fuera de loopback"
            }
            Fr => {
                "Un dossier racine du daemon (daemon.browse_root) est requis pour écouter hors loopback"
            }
            De => {
                "Für einen Bind außerhalb von Loopback ist ein Daemon-Basisordner (daemon.browse_root) erforderlich"
            }
            Zh => "绑定到非回环地址时必须设置守护进程浏览根目录（daemon.browse_root）",
        },
        Msg::BrowseRootInvalid => match lang {
            En => "Daemon browse root must be an existing directory",
            It => "La cartella base daemon deve essere una cartella esistente",
            Es => "La carpeta base del daemon debe ser una carpeta existente",
            Fr => "Le dossier racine du daemon doit être un dossier existant",
            De => "Der Daemon-Basisordner muss ein vorhandener Ordner sein",
            Zh => "守护进程浏览根目录必须是已存在的目录",
        },
        Msg::StagingDirectoryInvalid => match lang {
            En => "Disc staging directory must be an existing directory",
            It => "La cartella di staging dischi deve essere una cartella esistente",
            Es => "La carpeta temporal de discos debe ser una carpeta existente",
            Fr => "Le dossier temporaire des disques doit être un dossier existant",
            De => "Der Zwischenordner für Discs muss ein vorhandener Ordner sein",
            Zh => "光盘暂存目录必须是已存在的目录",
        },
        Msg::MakemkvconInvalid => match lang {
            En => "MakeMKV path must be an existing file named makemkvcon or makemkvcon64",
            It => {
                "Il percorso di MakeMKV deve essere un file esistente chiamato makemkvcon o makemkvcon64"
            }
            Es => {
                "La ruta de MakeMKV debe ser un archivo existente llamado makemkvcon o makemkvcon64"
            }
            Fr => {
                "Le chemin de MakeMKV doit être un fichier existant nommé makemkvcon ou makemkvcon64"
            }
            De => {
                "Der MakeMKV-Pfad muss eine vorhandene Datei namens makemkvcon oder makemkvcon64 sein"
            }
            Zh => "MakeMKV 路径必须是名为 makemkvcon 或 makemkvcon64 的已存在文件",
        },
        Msg::TokenTooShort => match lang {
            En => "Access token must contain at least 32 characters",
            It => "Il token di accesso deve contenere almeno 32 caratteri",
            Es => "El token de acceso debe contener al menos 32 caracteres",
            Fr => "Le jeton d'accès doit contenir au moins 32 caractères",
            De => "Das Zugriffstoken muss mindestens 32 Zeichen enthalten",
            Zh => "访问令牌必须至少包含 32 个字符",
        },
        Msg::SettingsRestoreFailed => match lang {
            En => {
                "The settings were refused, but config.toml still holds them: the previous settings could not be written back"
            }
            It => {
                "Le impostazioni sono state rifiutate, ma config.toml le contiene ancora: non è stato possibile riscrivere quelle precedenti"
            }
            Es => {
                "La configuración se rechazó, pero config.toml aún la contiene: no se pudo volver a escribir la anterior"
            }
            Fr => {
                "Les paramètres ont été refusés, mais config.toml les contient encore : les paramètres précédents n'ont pas pu être réécrits"
            }
            De => {
                "Die Einstellungen wurden abgelehnt, stehen aber noch in config.toml: die vorherigen Einstellungen konnten nicht zurückgeschrieben werden"
            }
            Zh => "设置已被拒绝，但 config.toml 中仍保存着它们：无法写回之前的设置",
        },
        Msg::OutputDirectoryOutsideBrowseRoot => match lang {
            En => "Output directory must be an existing directory inside the daemon browse root",
            It => {
                "La cartella di output deve essere una cartella esistente dentro la cartella base daemon"
            }
            Es => {
                "La carpeta de salida debe ser una carpeta existente dentro de la carpeta base del daemon"
            }
            Fr => {
                "Le dossier de sortie doit être un dossier existant dans le dossier racine du daemon"
            }
            De => "Der Ausgabeordner muss ein vorhandener Ordner im Daemon-Basisordner sein",
            Zh => "输出目录必须是守护进程浏览根目录内的现有目录",
        },
        Msg::BrowseRootExcludesJobs => match lang {
            En => "The new browse root leaves out one or more queued jobs",
            It => "La nuova cartella base esclude uno o più lavori in coda",
            Es => "La nueva carpeta base deja fuera uno o más trabajos en cola",
            Fr => "Le nouveau dossier racine exclut une ou plusieurs tâches de la file",
            De => {
                "Der neue Basisordner schließt einen oder mehrere Aufträge in der Warteschlange aus"
            }
            Zh => "新的浏览根目录不包含一个或多个排队中的任务",
        },
        Msg::ThresholdTooLowToDelete => match lang {
            En => "A VMAF threshold of 0 proves nothing; raise it or turn off deleting the source",
            It => {
                "Una soglia VMAF di 0 non dimostra nulla: alzala o disattiva l'eliminazione dell'originale"
            }
            Es => {
                "Un umbral VMAF de 0 no demuestra nada: súbelo o desactiva el borrado del original"
            }
            Fr => {
                "Un seuil VMAF de 0 ne prouve rien : augmentez-le ou désactivez la suppression de la source"
            }
            De => {
                "Ein VMAF-Schwellenwert von 0 belegt nichts: Erhöhen Sie ihn oder schalten Sie das Löschen der Quelle aus"
            }
            Zh => "VMAF 阈值为 0 无法证明任何内容：请提高阈值或关闭删除源文件",
        },
        Msg::QueuedRipsPinStagingDirectory => match lang {
            En => "Queued disc rips are stored in the current staging directory",
            It => "Le estrazioni dei dischi in coda si trovano nella cartella di staging attuale",
            Es => "Las extracciones de discos en cola están en la carpeta de preparación actual",
            Fr => "Les extractions de disques en file sont dans le dossier de préparation actuel",
            De => "Ausgelesene Discs in der Warteschlange liegen im aktuellen Staging-Ordner",
            Zh => "队列中的光盘翻录保存在当前暂存目录中",
        },
        Msg::QueuedRipsNeedOutputDirectory => match lang {
            En => "Queued disc rips need an output directory",
            It => "Le estrazioni dei dischi in coda richiedono una cartella di output",
            Es => "Las extracciones de discos en cola necesitan una carpeta de salida",
            Fr => "Les extractions de disques en file ont besoin d'un dossier de sortie",
            De => "Ausgelesene Discs in der Warteschlange benötigen einen Ausgabeordner",
            Zh => "队列中的光盘翻录需要输出目录",
        },
        Msg::CfgGroupTracks | Msg::TracksTitle => match lang {
            En => "Tracks",
            It => "Tracce",
            Es => "Pistas",
            Fr => "Pistes",
            De => "Spuren",
            Zh => "轨道",
        },
        Msg::CfgGroupDisc => match lang {
            En | De => "Disc",
            It | Es => "Disco",
            Fr => "Disque",
            Zh => "光盘",
        },
        Msg::CfgVmafThreshold => match lang {
            En => "VMAF Threshold",
            It => "Soglia VMAF",
            Es => "Umbral VMAF",
            Fr => "Seuil VMAF",
            De => "VMAF-Schwelle",
            Zh => "VMAF 阈值",
        },
        Msg::CfgVmafEnabled => match lang {
            En => "VMAF Enabled",
            It => "VMAF attivo",
            Es => "VMAF activado",
            Fr => "VMAF activé",
            De => "VMAF aktiviert",
            Zh => "启用 VMAF",
        },
        Msg::CfgDeleteSource => match lang {
            En => "Delete Source if VMAF Passes",
            It => "Elimina sorgente se VMAF OK",
            Es => "Eliminar origen si VMAF OK",
            Fr => "Supprimer la source si VMAF OK",
            De => "Quelle löschen bei VMAF-Erfolg",
            Zh => "VMAF 达标后删除源文件",
        },
        Msg::CfgSvtPreset => match lang {
            En => "SVT-AV1 Preset",
            It => "Preset SVT-AV1",
            Es => "Preajuste SVT-AV1",
            Fr => "Préréglage SVT-AV1",
            De => "SVT-AV1-Voreinstellung",
            Zh => "SVT-AV1 预设",
        },
        Msg::CfgNvencPreset => match lang {
            En => "NVENC Preset",
            It => "Preset NVENC",
            Es => "Preajuste NVENC",
            Fr => "Préréglage NVENC",
            De => "NVENC-Voreinstellung",
            Zh => "NVENC 预设",
        },
        Msg::CfgQualityPreset => match lang {
            En => "Quality Preset",
            It => "Preset qualità",
            Es => "Preajuste de calidad",
            Fr => "Préréglage de qualité",
            De => "Qualitätsvoreinstellung",
            Zh => "质量预设",
        },
        Msg::QpLow => match lang {
            En => "Low",
            It => "Bassa",
            Es => "Baja",
            Fr => "Basse",
            De => "Niedrig",
            Zh => "低",
        },
        Msg::QpMedium => match lang {
            En => "Medium",
            It | Es => "Media",
            Fr => "Moyenne",
            De => "Mittel",
            Zh => "中",
        },
        Msg::QpHigh => match lang {
            En => "High",
            It | Es => "Alta",
            Fr => "Haute",
            De => "Hoch",
            Zh => "高",
        },
        Msg::CfgCrfMode => match lang {
            En => "CRF Selection",
            It => "Scelta del CRF",
            Es => "Selección de CRF",
            Fr => "Choix du CRF",
            De => "CRF-Auswahl",
            Zh => "CRF 选择",
        },
        Msg::CrfModeFixed => match lang {
            En => "Fixed",
            It => "Fisso",
            Es => "Fijo",
            Fr => "Fixe",
            De => "Fest",
            Zh => "固定",
        },
        Msg::ValueAutomatic | Msg::CrfModeAuto => match lang {
            En => "Automatic",
            It => "Automatico",
            Es => "Automático",
            Fr => "Automatique",
            De => "Automatisch",
            Zh => "自动",
        },
        Msg::CrfModeHint => match lang {
            En => {
                "Automatic encodes short samples at several CRF values and keeps the highest one that meets the VMAF threshold. A full encode that still misses it is redone once at a lower CRF."
            }
            It => {
                "Automatico codifica brevi campioni con diversi valori di CRF e sceglie il più alto che raggiunge la soglia VMAF. Una codifica completa che la manca viene rifatta una volta con un CRF più basso."
            }
            Es => {
                "Automático codifica muestras cortas con varios valores de CRF y elige el más alto que alcanza el umbral VMAF. Una codificación completa que no lo alcanza se repite una vez con un CRF más bajo."
            }
            Fr => {
                "Automatique encode de courts extraits à plusieurs valeurs de CRF et retient la plus haute qui atteint le seuil VMAF. Un encodage complet qui le manque est refait une fois avec un CRF plus bas."
            }
            De => {
                "Automatisch kodiert kurze Ausschnitte mit mehreren CRF-Werten und wählt den höchsten, der die VMAF-Schwelle erreicht. Eine vollständige Kodierung, die sie verfehlt, wird einmal mit niedrigerem CRF wiederholt."
            }
            Zh => {
                "自动模式会用多个 CRF 值编码短片段，并选择达到 VMAF 阈值的最高值。完整编码仍未达标时，会以更低的 CRF 重新编码一次。"
            }
        },
        Msg::QpCustom => match lang {
            En => "Custom",
            It => "Personalizzato",
            Es => "Personalizado",
            Fr => "Personnalisé",
            De => "Benutzerdefiniert",
            Zh => "自定义",
        },
        // Resolution/rate-factor labels are technical and stay language-invariant.
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => match lang {
            En => "Film Grain",
            It => "Grana pellicola",
            Es => "Grano de película",
            Fr => "Grain de film",
            De => "Filmkorn",
            Zh => "胶片颗粒",
        },
        Msg::CfgQsvQuality => match lang {
            En => "QSV Quality",
            It => "Qualità QSV",
            Es => "Calidad QSV",
            Fr => "Qualité QSV",
            De => "QSV-Qualität",
            Zh => "QSV 质量",
        },
        Msg::CfgAmfQuality => match lang {
            En => "AMF Quality",
            It => "Qualità AMF",
            Es => "Calidad AMF",
            Fr => "Qualité AMF",
            De => "AMF-Qualität",
            Zh => "AMF 质量",
        },
        Msg::EncoderSvtAv1 => match lang {
            En | It | Es => "SVT-AV1 (software)",
            Fr => "SVT-AV1 (logiciel)",
            De => "SVT-AV1 (Software)",
            Zh => "SVT-AV1（软件）",
        },
        Msg::VmafMinScore => match lang {
            En | It | Fr => "(min {score})",
            Es => "(mín {score})",
            De => "(Min. {score})",
            Zh => "（最低 {score}）",
        },
        Msg::CfgOutputSuffix => match lang {
            En => "Output Suffix",
            It => "Suffisso output",
            Es => "Sufijo de salida",
            Fr => "Suffixe de sortie",
            De => "Ausgabe-Suffix",
            Zh => "输出后缀",
        },
        Msg::CfgOutputContainer => match lang {
            En => "Output Container",
            It => "Contenitore output",
            Es => "Contenedor de salida",
            Fr => "Conteneur de sortie",
            De => "Ausgabecontainer",
            Zh => "输出容器",
        },
        Msg::CfgSameDirectory => match lang {
            En => "Same Directory Output",
            It => "Output nella stessa cartella",
            Es => "Salida en la misma carpeta",
            Fr => "Sortie dans le même dossier",
            De => "Ausgabe im selben Ordner",
            Zh => "输出到同一目录",
        },
        Msg::CfgAudioLanguages => match lang {
            En => "Preferred Audio Languages",
            It => "Lingue audio preferite",
            Es => "Idiomas de audio preferidos",
            Fr => "Langues audio préférées",
            De => "Bevorzugte Audiosprachen",
            Zh => "首选音频语言",
        },
        Msg::CfgSubtitleLanguages => match lang {
            En => "Preferred Subtitle Languages",
            It => "Lingue sottotitoli preferite",
            Es => "Idiomas de subtítulos preferidos",
            Fr => "Langues de sous-titres préférées",
            De => "Bevorzugte Untertitelsprachen",
            Zh => "首选字幕语言",
        },
        Msg::GroupAppearance => match lang {
            En => "Appearance",
            It => "Aspetto",
            Es => "Apariencia",
            Fr => "Apparence",
            De => "Darstellung",
            Zh => "外观",
        },
        Msg::CfgTheme => match lang {
            En => "Theme",
            It | Es => "Tema",
            Fr => "Thème",
            De => "Farbschema",
            Zh => "主题",
        },
        Msg::ThemePreview => match lang {
            En => "Theme preview",
            It => "Anteprima del tema",
            Es => "Vista previa del tema",
            Fr => "Aperçu du thème",
            De => "Vorschau des Farbschemas",
            Zh => "主题预览",
        },
        Msg::ThemeHint => match lang {
            En => "←/→ previews the theme. Save applies it to your account, not the daemon.",
            It => {
                "←/→ mostra l’anteprima. Il tema viene salvato per il tuo account, non per il demone."
            }
            Es => "←/→ muestra la vista previa. El tema se guarda en tu cuenta, no en el servicio.",
            Fr => {
                "←/→ affiche un aperçu. Le thème est enregistré pour votre compte, pas pour le démon."
            }
            De => {
                "←/→ zeigt die Vorschau. Das Farbschema wird für dein Konto gespeichert, nicht für den Daemon."
            }
            Zh => "按 ←/→ 预览主题。主题仅保存到你的账户，不影响守护进程。",
        },
        Msg::CfgIcons => match lang {
            En => "Icons",
            It => "Icone",
            Es => "Iconos",
            Fr => "Icônes",
            De => "Symbole",
            Zh => "图标",
        },
        Msg::CfgBorders => match lang {
            En => "Borders",
            It => "Bordi",
            Es => "Bordes",
            Fr => "Bordures",
            De => "Rahmen",
            Zh => "边框",
        },
        Msg::CfgMotion => match lang {
            En => "Animate activity",
            It => "Anima le attività",
            Es => "Animar la actividad",
            Fr => "Animer l’activité",
            De => "Aktivität animieren",
            Zh => "活动动画",
        },
        Msg::BordersRounded => match lang {
            En => "Rounded",
            It => "Arrotondati",
            Es => "Redondeados",
            Fr => "Arrondies",
            De => "Abgerundet",
            Zh => "圆角",
        },
        Msg::BordersPlain => match lang {
            En => "Plain",
            It => "Semplici",
            Es | Fr => "Simples",
            De => "Schlicht",
            Zh => "直角",
        },
        Msg::IconsHint => match lang {
            En => {
                "Nerd Font needs a patched font in this terminal. ASCII also simplifies borders and punctuation."
            }
            It => {
                "Nerd Font richiede un font modificato in questo terminale. ASCII semplifica anche bordi e punteggiatura."
            }
            Es => {
                "Nerd Font necesita una fuente modificada en esta terminal. ASCII también simplifica los bordes y la puntuación."
            }
            Fr => {
                "Nerd Font nécessite une police modifiée dans ce terminal. ASCII simplifie aussi les bordures et la ponctuation."
            }
            De => {
                "Nerd Font benötigt eine angepasste Schriftart in diesem Terminal. ASCII vereinfacht auch Rahmen und Satzzeichen."
            }
            Zh => "Nerd Font 需要终端安装补丁字体。ASCII 还会简化边框和标点。",
        },
        Msg::MotionHint => match lang {
            En => "Animates work that has no percentage, such as analysis and verification.",
            It => "Anima il lavoro senza percentuale, come analisi e verifica.",
            Es => "Anima el trabajo sin porcentaje, como el análisis y la verificación.",
            Fr => "Anime les tâches sans pourcentage, comme l’analyse et la vérification.",
            De => "Animiert Vorgänge ohne Prozentangabe, etwa Analyse und Prüfung.",
            Zh => "为没有百分比的工作（如分析和验证）显示动画。",
        },
        Msg::AppearanceLoadFailed => match lang {
            En => "Cannot load appearance.toml. Using the default appearance.",
            It => "Impossibile caricare appearance.toml. Uso l’aspetto predefinito.",
            Es => "No se pudo cargar appearance.toml. Se usa la apariencia predeterminada.",
            Fr => "Impossible de charger appearance.toml. L’apparence par défaut est utilisée.",
            De => {
                "appearance.toml kann nicht geladen werden. Die Standarddarstellung wird verwendet."
            }
            Zh => "无法加载 appearance.toml，已使用默认外观。",
        },
        Msg::AppearanceSaveFailed => match lang {
            En => "Could not save appearance.toml. No settings sent to the daemon: {error}",
            It => {
                "Impossibile salvare appearance.toml. Nessuna impostazione inviata al demone: {error}"
            }
            Es => "No se pudo guardar appearance.toml. No se enviaron ajustes al servicio: {error}",
            Fr => {
                "Échec de l’enregistrement de appearance.toml. Aucun réglage envoyé au démon : {error}"
            }
            De => {
                "appearance.toml konnte nicht gespeichert werden. Keine Einstellungen an den Daemon gesendet: {error}"
            }
            Zh => "无法保存 appearance.toml，未向守护进程发送设置：{error}",
        },
        Msg::AppearanceOnlySaved => match lang {
            En => "Appearance saved locally. Daemon settings not confirmed: {error}",
            It => "Aspetto salvato in locale. Impostazioni del demone non confermate: {error}",
            Es => "Apariencia guardada localmente. Ajustes del servicio sin confirmar: {error}",
            Fr => "Apparence enregistrée localement. Réglages du démon non confirmés : {error}",
            De => "Darstellung lokal gespeichert. Daemon-Einstellungen nicht bestätigt: {error}",
            Zh => "外观已保存到本地，守护进程设置尚未确认：{error}",
        },
        Msg::SettingsSavePending => match lang {
            En => "Waiting for the previous save. Try again after the daemon replies.",
            It => "Salvataggio in corso. Riprova dopo la risposta del demone.",
            Es => "Guardado en curso. Vuelve a intentarlo cuando responda el servicio.",
            Fr => "Enregistrement en cours. Réessayez après la réponse du démon.",
            De => "Speichervorgang läuft. Versuche es nach der Antwort des Daemons erneut.",
            Zh => "正在等待上次保存的结果。请在守护进程响应后重试。",
        },
        Msg::CfgLanguage => match lang {
            En => "Language",
            It => "Lingua",
            Es => "Idioma",
            Fr => "Langue",
            De => "Sprache",
            Zh => "语言",
        },
        Msg::CfgDaemonAutostart => match lang {
            En => "Run at Startup",
            It => "Avvia all'accesso",
            Es => "Ejecutar al iniciar sesión",
            Fr => "Démarrer à la connexion",
            De => "Beim Anmelden starten",
            Zh => "登录时启动",
        },
        Msg::CfgDaemonAutostartHint => match lang {
            En => {
                "Start the daemon at login to resume queued work without opening the TUI. Applies immediately, without saving."
            }
            It => {
                "Avvia il daemon all’accesso per riprendere i lavori in coda senza aprire la TUI. Si applica subito, senza salvare."
            }
            Es => {
                "Inicia el daemon al iniciar sesión para reanudar la cola sin abrir la TUI. Se aplica al instante, sin guardar."
            }
            Fr => {
                "Démarrer le daemon à la connexion pour reprendre les tâches en attente sans ouvrir la TUI. S’applique immédiatement, sans enregistrer."
            }
            De => {
                "Den Daemon bei der Anmeldung starten, um die Warteschlange ohne Öffnen der TUI fortzusetzen. Wird sofort übernommen, ohne Speichern."
            }
            Zh => "登录时启动守护进程，无需打开终端界面即可恢复队列中的任务。立即生效，无需保存。",
        },
        Msg::CfgDaemonBindAddress => match lang {
            En => "Daemon Bind Address",
            It => "Indirizzo di ascolto daemon",
            Es => "Dirección de escucha del daemon",
            Fr => "Adresse d'écoute du daemon",
            De => "Daemon-Bindungsadresse",
            Zh => "守护进程监听地址",
        },
        Msg::CfgDaemonPort => match lang {
            En => "Daemon Port",
            It => "Porta daemon",
            Es => "Puerto del daemon",
            Fr => "Port du daemon",
            De => "Daemon-Port",
            Zh => "守护进程端口",
        },
        Msg::CfgDaemonBrowseRoot => match lang {
            En => "Daemon Browse Root",
            It => "Cartella base daemon",
            Es => "Carpeta base del daemon",
            Fr => "Dossier racine du daemon",
            De => "Daemon-Basisordner",
            Zh => "守护进程浏览根目录",
        },
        Msg::CfgMakemkvconPath => match lang {
            En => "MakeMKV Executable",
            It => "Eseguibile MakeMKV",
            Es => "Ejecutable de MakeMKV",
            Fr => "Exécutable MakeMKV",
            De => "MakeMKV-Programm",
            Zh => "MakeMKV 可执行文件",
        },
        Msg::CfgStagingDirectory => match lang {
            En => "Disc Staging Directory",
            It => "Cartella di staging dischi",
            Es => "Carpeta temporal de discos",
            Fr => "Dossier temporaire des disques",
            De => "Zwischenordner für Discs",
            Zh => "光盘暂存目录",
        },
        Msg::CfgCrop => match lang {
            En => "Crop black bars",
            It => "Ritaglia le bande nere",
            Es => "Recortar bandas negras",
            Fr => "Recadrer les bandes noires",
            De => "Schwarze Balken entfernen",
            Zh => "裁剪黑边",
        },
        Msg::CfgDeinterlace => match lang {
            En => "Deinterlace",
            It => "Deinterlaccia",
            Es => "Desentrelazar",
            Fr => "Désentrelacer",
            De => "Deinterlacing",
            Zh => "去隔行",
        },
        Msg::CfgInverseTelecine => match lang {
            En => "Inverse telecine",
            It | Es => "Telecine inverso",
            Fr => "Télécinéma inverse",
            De => "Inverse Telecine",
            Zh => "反胶转视",
        },
        Msg::CfgDiscRipsOnly => match lang {
            En => "Crop/deinterlace disc rips only",
            It => "Ritaglia/deinterlaccia solo i dischi",
            Es => "Recortar/desentrelazar solo discos",
            Fr => "Recadrer/désentrelacer les disques seulement",
            De => "Nur Disc-Rips beschneiden/deinterlacen",
            Zh => "仅对光盘提取裁剪/去隔行",
        },
        Msg::CfgDeleteProcessedSource => match lang {
            En => "Delete cropped/deinterlaced sources",
            It => "Elimina sorgenti ritagliate/deinterlacciate",
            Es => "Eliminar orígenes recortados/desentrelazados",
            Fr => "Supprimer les sources recadrées/désentrelacées",
            De => "Beschnittene/deinterlacte Quellen löschen",
            Zh => "删除已裁剪/去隔行的源文件",
        },
        Msg::DeleteProcessedSourceWarning => match lang {
            En => {
                "VMAF compares against the source cropped or deinterlaced the same way: it cannot show that the crop or deinterlace itself was right."
            }
            It => {
                "VMAF confronta con la sorgente ritagliata o deinterlacciata allo stesso modo: non può dimostrare che il ritaglio o il deinterlacciamento fossero corretti."
            }
            Es => {
                "VMAF compara con el origen recortado o desentrelazado de la misma forma: no puede demostrar que el recorte o el desentrelazado fueran correctos."
            }
            Fr => {
                "VMAF compare à la source recadrée ou désentrelacée de la même façon : il ne peut pas montrer que le recadrage ou le désentrelacement étaient justes."
            }
            De => {
                "VMAF vergleicht mit der gleich beschnittenen oder deinterlacten Quelle: Es kann nicht zeigen, dass der Beschnitt oder das Deinterlacing selbst richtig war."
            }
            Zh => "VMAF 与以相同方式裁剪或去隔行的源进行比较：无法证明裁剪或去隔行本身是正确的。",
        },
        Msg::InverseTelecineHint => match lang {
            En => {
                "Telecined film (NTSC DVD) is restored to its original frames instead of deinterlaced. Needs Deinterlace."
            }
            It => {
                "I film in telecine (DVD NTSC) tornano ai fotogrammi originali invece di essere deinterlacciati. Richiede Deinterlaccia."
            }
            Es => {
                "Las películas con telecine (DVD NTSC) recuperan sus fotogramas originales en lugar de desentrelazarse. Requiere Desentrelazar."
            }
            Fr => {
                "Les films télécinémas (DVD NTSC) retrouvent leurs images d'origine au lieu d'être désentrelacés. Nécessite Désentrelacer."
            }
            De => {
                "Telecine-Filme (NTSC-DVD) erhalten ihre Originalbilder zurück, statt deinterlaced zu werden. Erfordert Deinterlacing."
            }
            Zh => "胶转视影片（NTSC DVD）恢复为原始帧，而不是去隔行。需要开启去隔行。",
        },
        Msg::CfgDaemonAuthToken => match lang {
            En => "Daemon Access Token",
            It => "Token di accesso daemon",
            Es => "Token de acceso del daemon",
            Fr => "Jeton d'accès du daemon",
            De => "Daemon-Zugriffstoken",
            Zh => "守护进程访问令牌",
        },
        Msg::CfgDaemonAllowInsecureLan => match lang {
            En => "Allow insecure LAN bind (plain HTTP)",
            It => "Consenti bind LAN non sicuro (HTTP in chiaro)",
            Es => "Permitir bind LAN inseguro (HTTP sin cifrar)",
            Fr => "Autoriser une écoute LAN non sécurisée (HTTP clair)",
            De => "Unsicheren LAN-Bind erlauben (Klartext-HTTP)",
            Zh => "允许不安全的局域网绑定（明文 HTTP）",
        },
        Msg::CfgDaemonBehindProxy => match lang {
            En => "Behind a reverse proxy",
            It => "Dietro un reverse proxy",
            Es => "Detrás de un proxy inverso",
            Fr => "Derrière un reverse proxy",
            De => "Hinter einem Reverse-Proxy",
            Zh => "位于反向代理之后",
        },
        Msg::DaemonLegacyConsent => match lang {
            En => {
                "The daemon was disabled. Starting it may resume saved conversions. Run `av1converter --start` once to continue."
            }
            It => {
                "Il daemon era disabilitato. Avviandolo potresti riprendere le conversioni salvate. Esegui `av1converter --start` una volta per continuare."
            }
            Es => {
                "El daemon estaba deshabilitado. Al iniciarlo podrían reanudarse las conversiones guardadas. Ejecuta `av1converter --start` una vez para continuar."
            }
            Fr => {
                "Le daemon était désactivé. Son démarrage peut reprendre les conversions enregistrées. Lancez `av1converter --start` une fois pour continuer."
            }
            De => {
                "Der Daemon war deaktiviert. Beim Start können gespeicherte Konvertierungen fortgesetzt werden. Führe einmal `av1converter --start` aus, um fortzufahren."
            }
            Zh => {
                "守护进程之前已禁用。启动后可能会恢复已保存的转换任务。请运行一次 `av1converter --start` 以继续。"
            }
        },
        Msg::DaemonManualLan => match lang {
            En => {
                "Automatic startup requires a loopback address. Run `av1converter --start` to listen on the network."
            }
            It => {
                "L'avvio automatico richiede un indirizzo di loopback. Esegui `av1converter --start` per ascoltare sulla rete."
            }
            Es => {
                "El inicio automático requiere una dirección de bucle local. Ejecuta `av1converter --start` para escuchar en la red."
            }
            Fr => {
                "Le démarrage automatique nécessite une adresse de bouclage. Lancez `av1converter --start` pour écouter sur le réseau."
            }
            De => {
                "Der automatische Start erfordert eine Loopback-Adresse. Starte den Daemon mit `av1converter --start` für den Netzwerkzugriff."
            }
            Zh => "自动启动需要回环地址。要在网络上监听，请运行 `av1converter --start`。",
        },
        Msg::DaemonListening => match lang {
            En => "Daemon listening on",
            It => "Daemon in ascolto su",
            Es => "Daemon escuchando en",
            Fr => "Daemon à l'écoute sur",
            De => "Daemon lauscht auf",
            Zh => "守护进程监听于",
        },
        Msg::ConfigUnreadableRefused => match lang {
            En => "config.toml could not be read; fix or remove it and try again",
            It => "Impossibile leggere config.toml; correggilo o rimuovilo e riprova",
            Es => "No se pudo leer config.toml; corríjalo o elimínelo y vuelva a intentarlo",
            Fr => "Impossible de lire config.toml ; corrigez-le ou supprimez-le, puis réessayez",
            De => {
                "config.toml konnte nicht gelesen werden; korrigieren oder entfernen Sie die Datei und versuchen Sie es erneut"
            }
            Zh => "无法读取 config.toml；请修复或删除该文件后重试",
        },
        Msg::EncoderUnavailable => match lang {
            En => {
                "Warning: the selected encoder is missing from this FFmpeg build; every encode will fail."
            }
            It => {
                "Attenzione: l'encoder selezionato non è presente in questa build di FFmpeg; ogni conversione fallirà."
            }
            Es => {
                "Aviso: el codificador seleccionado no está en esta compilación de FFmpeg; todas las conversiones fallarán."
            }
            Fr => {
                "Attention : l'encodeur sélectionné est absent de cette version de FFmpeg ; tous les encodages échoueront."
            }
            De => {
                "Warnung: Der gewählte Encoder fehlt in diesem FFmpeg-Build; jede Kodierung wird fehlschlagen."
            }
            Zh => "警告：所选编码器不在此 FFmpeg 构建中；所有转换都将失败。",
        },
        Msg::DaemonTokenGenerated => match lang {
            En => {
                "No strong access token was set, so one has been generated and saved to the config. The daemon reads it from there."
            }
            It => {
                "Non era impostato un token di accesso sicuro: ne è stato generato uno e salvato nella configurazione. Il daemon lo legge da lì."
            }
            Es => {
                "No había un token de acceso seguro, así que se ha generado uno y guardado en la configuración. El daemon lo lee desde ahí."
            }
            Fr => {
                "Aucun jeton d'accès robuste n'était défini : un jeton a été généré et enregistré dans la configuration. Le daemon le lit depuis celle-ci."
            }
            De => {
                "Es war kein starkes Zugriffstoken gesetzt, daher wurde eines erzeugt und in der Konfiguration gespeichert. Der Daemon liest es von dort."
            }
            Zh => "未设置安全的访问令牌，已生成一个并保存到配置中。守护进程会从配置中读取它。",
        },
        Msg::DaemonPublicHttp => match lang {
            En => {
                "Warning: this network-facing daemon uses plain HTTP. Put it behind HTTPS or use it only on a trusted network."
            }
            It => {
                "Attenzione: questo daemon esposto in rete usa HTTP non cifrato. Proteggilo con HTTPS o usalo solo su una rete fidata."
            }
            Es => {
                "Aviso: este daemon expuesto a la red usa HTTP sin cifrar. Colócalo detrás de HTTPS o úsalo solo en una red de confianza."
            }
            Fr => {
                "Attention : ce daemon exposé au réseau utilise HTTP sans chiffrement. Placez-le derrière HTTPS ou limitez-le à un réseau fiable."
            }
            De => {
                "Warnung: Dieser im Netzwerk erreichbare Daemon verwendet unverschlüsseltes HTTP. Schalten Sie HTTPS davor oder nutzen Sie ihn nur in einem vertrauenswürdigen Netz."
            }
            Zh => {
                "警告：此网络守护进程使用未加密的 HTTP。请在前端配置 HTTPS，或仅在可信网络中使用。"
            }
        },
        Msg::DaemonPublicHttpRefused => match lang {
            En => {
                "Refusing a non-loopback bind over plain HTTP. Set daemon.allow_insecure_lan = true to opt in, or bind to 127.0.0.1 and use an HTTPS reverse proxy."
            }
            It => {
                "Rifiuto di un bind non-loopback su HTTP in chiaro. Imposta daemon.allow_insecure_lan = true per accettare, oppure usa 127.0.0.1 con un reverse proxy HTTPS."
            }
            Es => {
                "Se rechaza un bind fuera de loopback sobre HTTP sin cifrar. Pon daemon.allow_insecure_lan = true para aceptarlo, o usa 127.0.0.1 con un proxy HTTPS."
            }
            Fr => {
                "Refus d'une écoute hors loopback en HTTP clair. Définissez daemon.allow_insecure_lan = true pour accepter, ou écoutez sur 127.0.0.1 derrière un reverse proxy HTTPS."
            }
            De => {
                "Nicht-Loopback-Bind über Klartext-HTTP wird abgelehnt. Setzen Sie daemon.allow_insecure_lan = true, oder binden Sie an 127.0.0.1 hinter einem HTTPS-Reverse-Proxy."
            }
            Zh => {
                "拒绝在非回环地址上使用明文 HTTP。请设置 daemon.allow_insecure_lan = true，或绑定到 127.0.0.1 并使用 HTTPS 反向代理。"
            }
        },
        Msg::DaemonShuttingDown => match lang {
            En => "Shutting down, stopping current encode...",
            It => "Arresto in corso, interruzione della codifica corrente...",
            Es => "Apagando, deteniendo la codificación actual...",
            Fr => "Arrêt en cours, interruption de l'encodage actuel...",
            De => "Wird beendet, aktuelle Kodierung wird gestoppt...",
            Zh => "正在关闭，停止当前编码...",
        },
        Msg::DaemonStarted => match lang {
            En => "Daemon started in the background",
            It => "Daemon avviato in background",
            Es => "Daemon iniciado en segundo plano",
            Fr => "Daemon démarré en arrière-plan",
            De => "Daemon im Hintergrund gestartet",
            Zh => "守护进程已在后台启动",
        },
        Msg::DaemonStartFailed => match lang {
            En => "Daemon failed to start; see the log at",
            It => "Avvio del daemon non riuscito; vedi il log in",
            Es => "El daemon no pudo iniciarse; consulta el registro en",
            Fr => "Échec du démarrage du daemon ; consultez le journal dans",
            De => "Daemon konnte nicht gestartet werden; siehe Log unter",
            Zh => "守护进程启动失败；请查看日志：",
        },
        Msg::DaemonAlreadyRunning => match lang {
            En => "Daemon is already running",
            It => "Il daemon è già in esecuzione",
            Es => "El daemon ya está en ejecución",
            Fr => "Le daemon est déjà en cours d'exécution",
            De => "Daemon läuft bereits",
            Zh => "守护进程已在运行",
        },
        Msg::DaemonRefusedTuiEncoding => match lang {
            En => "A TUI (pid {pid}) is encoding. Finish or quit it before starting the daemon.",
            It => {
                "Una TUI (pid {pid}) sta codificando. Termina o chiudila prima di avviare il daemon."
            }
            Es => {
                "Una TUI (pid {pid}) está codificando. Termínala o ciérrala antes de iniciar el daemon."
            }
            Fr => {
                "Une TUI (pid {pid}) est en cours d'encodage. Terminez-la ou quittez-la avant de démarrer le daemon."
            }
            De => "Eine TUI (PID {pid}) kodiert gerade. Beende sie, bevor du den Daemon startest.",
            Zh => "TUI（pid {pid}）正在编码。请先完成或退出它，再启动守护进程。",
        },
        Msg::DaemonRunning => match lang {
            En => "Daemon is running",
            It => "Il daemon è in esecuzione",
            Es => "El daemon está en ejecución",
            Fr => "Le daemon est en cours d'exécution",
            De => "Daemon läuft",
            Zh => "守护进程正在运行",
        },
        Msg::DaemonNotRunning => match lang {
            En => "Daemon is not running",
            It => "Il daemon non è in esecuzione",
            Es => "El daemon no está en ejecución",
            Fr => "Le daemon n'est pas en cours d'exécution",
            De => "Daemon läuft nicht",
            Zh => "守护进程未运行",
        },
        Msg::DaemonStopped => match lang {
            En => "Daemon stopped",
            It => "Daemon arrestato",
            Es => "Daemon detenido",
            Fr => "Daemon arrêté",
            De => "Daemon beendet",
            Zh => "守护进程已停止",
        },
        Msg::DaemonStopFailed => match lang {
            En => "Failed to stop the daemon:",
            It => "Impossibile arrestare il daemon:",
            Es => "No se pudo detener el daemon:",
            Fr => "Échec de l'arrêt du daemon :",
            De => "Daemon konnte nicht beendet werden:",
            Zh => "无法停止守护进程：",
        },
        Msg::DaemonStopHint => match lang {
            En => "Stop it with: av1converter --stop",
            It => "Arrestalo con: av1converter --stop",
            Es => "Deténlo con: av1converter --stop",
            Fr => "Arrêtez-le avec : av1converter --stop",
            De => "Beenden mit: av1converter --stop",
            Zh => "使用 av1converter --stop 停止",
        },
        Msg::DaemonServiceStillStarting => match lang {
            En => {
                "The daemon is still starting; run av1converter --status in a moment to check it."
            }
            It => {
                "Il daemon si sta ancora avviando; esegui av1converter --status tra poco per controllarlo."
            }
            Es => {
                "El daemon todavía se está iniciando; ejecuta av1converter --status en un momento para comprobarlo."
            }
            Fr => {
                "Le daemon démarre encore ; lancez av1converter --status dans un instant pour le vérifier."
            }
            De => "Der Daemon startet noch; prüfen Sie ihn gleich mit av1converter --status.",
            Zh => "守护进程仍在启动；稍后运行 av1converter --status 查看状态。",
        },
        Msg::DaemonServiceInstalled => match lang {
            En => "Daemon will start at login",
            It => "Il daemon si avvierà all'accesso",
            Es => "El daemon se iniciará al iniciar sesión",
            Fr => "Le daemon démarrera à la connexion",
            De => "Daemon startet bei der Anmeldung",
            Zh => "守护进程将在登录时启动",
        },
        Msg::DaemonServiceUninstalled => match lang {
            En => "Daemon will no longer start at login",
            It => "Il daemon non si avvierà più all'accesso",
            Es => "El daemon ya no se iniciará al iniciar sesión",
            Fr => "Le daemon ne démarrera plus à la connexion",
            De => "Daemon startet nicht mehr bei der Anmeldung",
            Zh => "守护进程不再于登录时启动",
        },
        Msg::DaemonServiceFailed => match lang {
            En => "Could not update login autostart:",
            It => "Impossibile aggiornare l'avvio automatico:",
            Es => "No se pudo actualizar el inicio automático:",
            Fr => "Impossible de mettre à jour le démarrage automatique :",
            De => "Autostart konnte nicht geändert werden:",
            Zh => "无法更新登录自启动：",
        },
        Msg::DaemonServiceUnsupported => match lang {
            En => "Starting at login is only supported on Linux (systemd) and macOS",
            It => "L'avvio all'accesso è supportato solo su Linux (systemd) e macOS",
            Es => "El arranque al iniciar sesión solo está disponible en Linux (systemd) y macOS",
            Fr => {
                "Le démarrage à la connexion n'est pris en charge que sous Linux (systemd) et macOS"
            }
            De => "Start bei Anmeldung wird nur unter Linux (systemd) und macOS unterstützt",
            Zh => "登录时启动仅支持 Linux（systemd）和 macOS",
        },
        Msg::DaemonServiceLingerHint => match lang {
            En => "On a headless machine, run: loginctl enable-linger $USER",
            It => "Su una macchina senza sessione grafica: loginctl enable-linger $USER",
            Es => "En una máquina sin sesión gráfica: loginctl enable-linger $USER",
            Fr => "Sur une machine sans session graphique : loginctl enable-linger $USER",
            De => "Auf einem Rechner ohne grafische Sitzung: loginctl enable-linger $USER",
            Zh => "在无图形会话的机器上请运行：loginctl enable-linger $USER",
        },
        Msg::DaemonAutostartOn => match lang {
            En => "Starts at login",
            It => "Si avvia all'accesso",
            Es => "Se inicia al iniciar sesión",
            Fr => "Démarre à la connexion",
            De => "Startet bei der Anmeldung",
            Zh => "登录时启动",
        },
        Msg::DaemonAutostartOff => match lang {
            En => "Does not start at login",
            It => "Non si avvia all'accesso",
            Es => "No se inicia al iniciar sesión",
            Fr => "Ne démarre pas à la connexion",
            De => "Startet nicht bei der Anmeldung",
            Zh => "登录时不启动",
        },
        // ── TUI screens ─────────────────────────────────────────────────────
        Msg::ClearFinished => match lang {
            En => "Clear finished",
            It => "Rimuovi completati",
            Es => "Quitar completados",
            Fr => "Effacer les terminés",
            De => "Fertige entfernen",
            Zh => "清除已完成",
        },
        Msg::SelectFolderRecursive => match lang {
            En => "Select a folder (recursive)",
            It => "Seleziona una cartella (ricorsiva)",
            Es => "Seleccionar una carpeta (recursiva)",
            Fr => "Sélectionner un dossier (récursif)",
            De => "Ordner wählen (rekursiv)",
            Zh => "选择文件夹（递归）",
        },
        Msg::TracksLocked => match lang {
            En => "This job is already encoding — tracks cannot be changed.",
            It => "Questo lavoro è già in codifica — le tracce non sono modificabili.",
            Es => "Este trabajo ya se está codificando — las pistas no se pueden cambiar.",
            Fr => "Cette tâche est déjà en cours d'encodage — les pistes ne sont plus modifiables.",
            De => "Dieser Auftrag wird bereits kodiert — Spuren können nicht geändert werden.",
            Zh => "此任务正在编码 — 无法更改轨道。",
        },
        Msg::ApplyRemaining => match lang {
            En => "Apply to remaining files",
            It => "Applica ai file rimanenti",
            Es => "Aplicar a los archivos restantes",
            Fr => "Appliquer aux fichiers restants",
            De => "Auf verbleibende Dateien anwenden",
            Zh => "应用于剩余文件",
        },
        Msg::TracksApplied => match lang {
            En => "Applied to {n} files",
            It => "Applicato a {n} file",
            Es => "Aplicado a {n} archivos",
            Fr => "Appliqué à {n} fichiers",
            De => "Auf {n} Dateien angewendet",
            Zh => "已应用于 {n} 个文件",
        },
        Msg::SelectAll => match lang {
            En => "Select all",
            It => "Seleziona tutto",
            Es => "Seleccionar todo",
            Fr => "Tout sélectionner",
            De => "Alle auswählen",
            Zh => "全选",
        },
        Msg::ClearAll => match lang {
            En => "Clear all",
            It => "Deseleziona tutto",
            Es => "Deseleccionar todo",
            Fr => "Tout désélectionner",
            De => "Auswahl aufheben",
            Zh => "全部取消",
        },
        Msg::RemovedFinished => match lang {
            En => "Removed {n} finished job(s)",
            It => "Rimossi {n} lavori completati",
            Es => "Se quitaron {n} trabajos completados",
            Fr => "{n} tâche(s) terminée(s) retirée(s)",
            De => "{n} fertige Aufträge entfernt",
            Zh => "已移除 {n} 个已完成任务",
        },
        Msg::NothingAdded => match lang {
            En => "Nothing was added",
            It => "Nessun file aggiunto",
            Es => "No se añadió nada",
            Fr => "Rien n'a été ajouté",
            De => "Nichts hinzugefügt",
            Zh => "未添加任何文件",
        },
        Msg::RemoveFromQueue => match lang {
            En => "Remove from queue",
            It => "Rimuovi dalla coda",
            Es => "Quitar de la cola",
            Fr => "Retirer de la file",
            De => "Aus der Warteschlange entfernen",
            Zh => "从队列中移除",
        },
        Msg::GroupGeneral => match lang {
            En | Es => "General",
            It => "Generale",
            Fr => "Général",
            De => "Allgemein",
            Zh => "常规",
        },
        Msg::GroupQuality => match lang {
            En => "Quality",
            It => "Qualità",
            Es => "Calidad",
            Fr => "Qualité",
            De => "Qualität",
            Zh => "质量",
        },
        Msg::GroupPerformance => match lang {
            En | Fr => "Performance",
            It => "Prestazioni",
            Es => "Rendimiento",
            De => "Leistung",
            Zh => "性能",
        },
        Msg::GroupOutput => match lang {
            En | It => "Output",
            Es => "Salida",
            Fr => "Sortie",
            De => "Ausgabe",
            Zh => "输出",
        },
        Msg::GroupAudio => match lang {
            En | It | Es | Fr | De => "Audio",
            Zh => "音频",
        },
        Msg::GroupDaemon => match lang {
            En | It | Es | Fr | De => "Daemon",
            Zh => "守护进程",
        },
        Msg::GroupVideo => match lang {
            En => "Picture",
            It => "Immagine",
            Es => "Imagen",
            Fr => "Image",
            De => "Bild",
            Zh => "画面",
        },
        Msg::PictureCropped => match lang {
            En => "cropped to {width}×{height}",
            It => "ritagliato a {width}×{height}",
            Es => "recortado a {width}×{height}",
            Fr => "recadré en {width}×{height}",
            De => "beschnitten auf {width}×{height}",
            Zh => "已裁剪为 {width}×{height}",
        },
        Msg::PictureDeinterlaced => match lang {
            En | De => "deinterlaced",
            It => "deinterlacciato",
            Es => "desentrelazado",
            Fr => "désentrelacé",
            Zh => "已去隔行",
        },
        Msg::PictureInverseTelecined => match lang {
            En => "inverse telecined",
            It => "telecine inverso applicato",
            Es => "telecine inverso aplicado",
            Fr => "télécinéma inverse appliqué",
            De => "Inverse Telecine angewendet",
            Zh => "已反胶转视",
        },
        Msg::GroupRateFactors => match lang {
            En => "Rate factors",
            It => "Fattori di qualità",
            Es => "Factores de calidad",
            Fr => "Facteurs de qualité",
            De => "Ratenfaktoren",
            Zh => "码率因子",
        },
        Msg::CfgOutputDirectory => match lang {
            En => "Output directory",
            It => "Cartella di output",
            Es => "Carpeta de salida",
            Fr => "Dossier de sortie",
            De => "Ausgabeordner",
            Zh => "输出目录",
        },
        Msg::CfgSelectAllFallback => match lang {
            En => "Select all tracks as fallback",
            It => "Seleziona tutte le tracce come ripiego",
            Es => "Seleccionar todas las pistas como alternativa",
            Fr => "Sélectionner toutes les pistes en repli",
            De => "Alle Spuren als Rückfall auswählen",
            Zh => "回退时选择所有轨道",
        },
        Msg::CfgAudioModeOpus => match lang {
            En => "Convert to Opus",
            It => "Converti in Opus",
            Es => "Convertir a Opus",
            Fr => "Convertir en Opus",
            De => "In Opus konvertieren",
            Zh => "转换为 Opus",
        },
        Msg::RestartRequired => match lang {
            En => "Requires a daemon restart.",
            It => "Richiede il riavvio del daemon.",
            Es => "Requiere reiniciar el daemon.",
            Fr => "Nécessite le redémarrage du daemon.",
            De => "Erfordert einen Neustart des Daemons.",
            Zh => "需要重启守护进程。",
        },
        Msg::BackToQueue => match lang {
            En => "Back to queue",
            It => "Torna alla coda",
            Es => "Volver a la cola",
            Fr => "Retour à la file",
            De => "Zurück zur Warteschlange",
            Zh => "返回队列",
        },
        Msg::ConfirmTracks => match lang {
            En => "Confirm tracks",
            It => "Conferma tracce",
            Es => "Confirmar pistas",
            Fr => "Confirmer les pistes",
            De => "Spuren bestätigen",
            Zh => "确认轨道",
        },
        Msg::ErrOutsideBrowseRoot => match lang {
            En => "That path is outside the configured browse root.",
            It => "Quel percorso è fuori dalla cartella di navigazione configurata.",
            Es => "Esa ruta está fuera de la carpeta de navegación configurada.",
            Fr => "Ce chemin est en dehors du dossier de navigation configuré.",
            De => "Dieser Pfad liegt außerhalb des konfigurierten Navigationsordners.",
            Zh => "该路径不在配置的浏览根目录内。",
        },
        Msg::ErrPathMissing => match lang {
            En => "That path does not exist.",
            It => "Quel percorso non esiste.",
            Es => "Esa ruta no existe.",
            Fr => "Ce chemin n'existe pas.",
            De => "Dieser Pfad existiert nicht.",
            Zh => "该路径不存在。",
        },
        Msg::ErrNotVideoFile => match lang {
            En => "That file is not a video file.",
            It => "Quel file non è un file video.",
            Es => "Ese archivo no es un archivo de vídeo.",
            Fr => "Ce fichier n'est pas un fichier vidéo.",
            De => "Diese Datei ist keine Videodatei.",
            Zh => "该文件不是视频文件。",
        },
        Msg::ErrNotDirectory => match lang {
            En => "That path is not a folder.",
            It => "Quel percorso non è una cartella.",
            Es => "Esa ruta no es una carpeta.",
            Fr => "Ce chemin n'est pas un dossier.",
            De => "Dieser Pfad ist kein Ordner.",
            Zh => "该路径不是文件夹。",
        },
        Msg::ErrReadDirectory => match lang {
            En => "The folder cannot be read: {error}",
            It => "Impossibile leggere la cartella: {error}",
            Es => "No se puede leer la carpeta: {error}",
            Fr => "Le dossier ne peut pas être lu : {error}",
            De => "Der Ordner kann nicht gelesen werden: {error}",
            Zh => "无法读取该文件夹：{error}",
        },
        Msg::ErrJobEncoding => match lang {
            En => "That file is already encoding.",
            It => "Quel file è già in codifica.",
            Es => "Ese archivo ya se está codificando.",
            Fr => "Ce fichier est déjà en cours d'encodage.",
            De => "Diese Datei wird bereits kodiert.",
            Zh => "该文件正在编码中。",
        },
        Msg::ErrJobNotEditable => match lang {
            En => "That file is encoding or already finished.",
            It => "Quel file è in codifica o già terminato.",
            Es => "Ese archivo se está codificando o ya ha terminado.",
            Fr => "Ce fichier est en cours d'encodage ou déjà terminé.",
            De => "Diese Datei wird kodiert oder ist bereits fertig.",
            Zh => "该文件正在编码或已完成。",
        },
        Msg::ErrJobRipping => match lang {
            En => "That file is being ripped from the disc.",
            It => "Quel file è in estrazione dal disco.",
            Es => "Ese archivo se está extrayendo del disco.",
            Fr => "Ce fichier est en cours d'extraction depuis le disque.",
            De => "Diese Datei wird gerade von der Disc gelesen.",
            Zh => "该文件正在从光盘提取。",
        },
        Msg::ErrScanRunning => match lang {
            En => "Another recursive folder scan is already running.",
            It => "È già in corso un'altra scansione ricorsiva di cartelle.",
            Es => "Ya hay otro análisis recursivo de carpetas en curso.",
            Fr => "Une autre analyse récursive de dossiers est déjà en cours.",
            De => "Es läuft bereits ein anderer rekursiver Ordner-Scan.",
            Zh => "已有另一个递归文件夹扫描在运行。",
        },
        Msg::ErrScanDiscFirst => match lang {
            En => "Scan the disc before ripping from it.",
            It => "Scansiona il disco prima di estrarne i titoli.",
            Es => "Analiza el disco antes de extraer sus títulos.",
            Fr => "Analysez le disque avant d'en extraire les titres.",
            De => "Scannen Sie die Disc, bevor Sie davon rippen.",
            Zh => "请先扫描光盘再进行提取。",
        },
        Msg::ErrAutostartLocalOnly => match lang {
            En => "Autostart can only be changed from the machine running the daemon.",
            It => {
                "L'avvio automatico può essere modificato solo dal computer che esegue il daemon."
            }
            Es => {
                "El inicio automático solo puede cambiarse desde el equipo que ejecuta el daemon."
            }
            Fr => {
                "Le démarrage automatique ne peut être modifié que depuis la machine qui exécute le démon."
            }
            De => {
                "Der Autostart kann nur auf dem Rechner geändert werden, der den Daemon ausführt."
            }
            Zh => "自动启动只能在运行守护进程的计算机上更改。",
        },
        Msg::ErrIo => match lang {
            En => "I/O error during '{operation}' on '{path}': {message}",
            It => "Errore di I/O durante '{operation}' su '{path}': {message}",
            Es => "Error de E/S durante '{operation}' en '{path}': {message}",
            Fr => "Erreur d'E/S pendant '{operation}' sur '{path}' : {message}",
            De => "E/A-Fehler bei '{operation}' an '{path}': {message}",
            Zh => "在“{path}”上执行“{operation}”时发生 I/O 错误：{message}",
        },
        Msg::ErrAnalysisFailed => match lang {
            En => "Video analysis failed: {message}",
            It => "Analisi del video non riuscita: {message}",
            Es => "El análisis del vídeo ha fallado: {message}",
            Fr => "Échec de l'analyse vidéo : {message}",
            De => "Videoanalyse fehlgeschlagen: {message}",
            Zh => "视频分析失败：{message}",
        },
        Msg::ErrConfigFailed => match lang {
            En => "Configuration error: {message}",
            It => "Errore di configurazione: {message}",
            Es => "Error de configuración: {message}",
            Fr => "Erreur de configuration : {message}",
            De => "Konfigurationsfehler: {message}",
            Zh => "配置错误：{message}",
        },
        Msg::ErrVmafFailed => match lang {
            En => "VMAF calculation failed: {message}",
            It => "Calcolo VMAF non riuscito: {message}",
            Es => "El cálculo de VMAF ha fallado: {message}",
            Fr => "Échec du calcul VMAF : {message}",
            De => "VMAF-Berechnung fehlgeschlagen: {message}",
            Zh => "VMAF 计算失败：{message}",
        },
        Msg::ErrParseFailed => match lang {
            En => "Parse error in {context}: {message}",
            It => "Errore di analisi in {context}: {message}",
            Es => "Error de análisis en {context}: {message}",
            Fr => "Erreur d'analyse dans {context} : {message}",
            De => "Parserfehler in {context}: {message}",
            Zh => "{context} 解析错误：{message}",
        },
        Msg::ErrCommandFailed => match lang {
            En => "Command execution failed: {message}",
            It => "Esecuzione del comando non riuscita: {message}",
            Es => "La ejecución del comando ha fallado: {message}",
            Fr => "Échec de l'exécution de la commande : {message}",
            De => "Befehlsausführung fehlgeschlagen: {message}",
            Zh => "命令执行失败：{message}",
        },
        Msg::ErrAnalysisPanicked => match lang {
            En => "Analysis crashed on {path}",
            It => "L'analisi si è interrotta su {path}",
            Es => "El análisis ha fallado en {path}",
            Fr => "L'analyse a planté sur {path}",
            De => "Die Analyse ist bei {path} abgestürzt",
            Zh => "分析在 {path} 上崩溃",
        },
        Msg::ErrNoVideoStream => match lang {
            En => "The file has no video stream",
            It => "Il file non contiene alcun flusso video",
            Es => "El archivo no tiene ningún flujo de vídeo",
            Fr => "Le fichier ne contient aucun flux vidéo",
            De => "Die Datei enthält keinen Videostream",
            Zh => "该文件没有视频流",
        },
        Msg::ErrMissingDecoder => match lang {
            En => {
                "This FFmpeg cannot decode {codec}. Install a full FFmpeg build, then add the file again"
            }
            It => {
                "Questo FFmpeg non può decodificare {codec}. Installa una versione completa di FFmpeg, poi aggiungi di nuovo il file"
            }
            Es => {
                "Este FFmpeg no puede decodificar {codec}. Instala una versión completa de FFmpeg y vuelve a añadir el archivo"
            }
            Fr => {
                "Ce FFmpeg ne peut pas décoder {codec}. Installez une version complète de FFmpeg, puis ajoutez de nouveau le fichier"
            }
            De => {
                "Dieses FFmpeg kann {codec} nicht dekodieren. Installiere ein vollständiges FFmpeg und füge die Datei erneut hinzu"
            }
            Zh => "此 FFmpeg 无法解码 {codec}。请安装完整版 FFmpeg，然后重新添加该文件",
        },
        Msg::ErrSourceChangedSinceAnalysis => match lang {
            En => "The source changed since it was analysed; remove it and add it again",
            It => "La sorgente è cambiata dopo l'analisi; rimuovila e aggiungila di nuovo",
            Es => "El origen ha cambiado desde el análisis; quítalo y vuelve a añadirlo",
            Fr => "La source a changé depuis son analyse ; retirez-la et ajoutez-la de nouveau",
            De => "Die Quelle hat sich seit der Analyse geändert; entfernen und erneut hinzufügen",
            Zh => "源文件在分析后已更改；请移除后重新添加",
        },
        Msg::ErrSourceChangedWhilePreparing => match lang {
            En => "The source changed while the job was being prepared; remove it and add it again",
            It => {
                "La sorgente è cambiata durante la preparazione del lavoro; rimuovila e aggiungila di nuovo"
            }
            Es => {
                "El origen ha cambiado mientras se preparaba la tarea; quítalo y vuelve a añadirlo"
            }
            Fr => {
                "La source a changé pendant la préparation de la tâche ; retirez-la et ajoutez-la de nouveau"
            }
            De => {
                "Die Quelle hat sich während der Vorbereitung geändert; entfernen und erneut hinzufügen"
            }
            Zh => "任务准备期间源文件已更改；请移除后重新添加",
        },
        Msg::ErrSourceHoldFailed => match lang {
            En => "The source file could not be held open: {error}",
            It => "Impossibile mantenere aperto il file sorgente: {error}",
            Es => "No se ha podido mantener abierto el archivo de origen: {error}",
            Fr => "Impossible de garder le fichier source ouvert : {error}",
            De => "Die Quelldatei konnte nicht offen gehalten werden: {error}",
            Zh => "无法保持源文件处于打开状态：{error}",
        },
        Msg::ErrOutputIsInput => match lang {
            En => {
                "The output path is the same as the input file; check the output suffix and container"
            }
            It => {
                "Il percorso di uscita coincide con il file di ingresso; controlla suffisso e contenitore"
            }
            Es => {
                "La ruta de salida coincide con el archivo de entrada; comprueba el sufijo y el contenedor"
            }
            Fr => {
                "Le chemin de sortie est identique au fichier d'entrée ; vérifiez le suffixe et le conteneur"
            }
            De => "Der Ausgabepfad entspricht der Eingabedatei; Suffix und Container prüfen",
            Zh => "输出路径与输入文件相同；请检查输出后缀和封装格式",
        },
        Msg::ErrOutputExists => match lang {
            En => "The output file already exists and will not be overwritten",
            It => "Il file di uscita esiste già e non verrà sovrascritto",
            Es => "El archivo de salida ya existe y no se sobrescribirá",
            Fr => "Le fichier de sortie existe déjà et ne sera pas écrasé",
            De => "Die Ausgabedatei existiert bereits und wird nicht überschrieben",
            Zh => "输出文件已存在，不会被覆盖",
        },
        Msg::ErrOutputAppeared => match lang {
            En => "The output file appeared while encoding and will not be overwritten",
            It => "Il file di uscita è comparso durante la codifica e non verrà sovrascritto",
            Es => "El archivo de salida ha aparecido durante la codificación y no se sobrescribirá",
            Fr => "Le fichier de sortie est apparu pendant l'encodage et ne sera pas écrasé",
            De => {
                "Die Ausgabedatei ist während der Kodierung aufgetaucht und wird nicht überschrieben"
            }
            Zh => "输出文件在编码期间出现，不会被覆盖",
        },
        Msg::ErrEncodeShort => match lang {
            En => {
                "FFmpeg stopped {missing}s short of the source's {duration}s and still reported success"
            }
            It => {
                "FFmpeg si è fermato {missing}s prima dei {duration}s della sorgente segnalando comunque successo"
            }
            Es => {
                "FFmpeg se ha detenido {missing}s antes de los {duration}s del origen y aun así ha indicado éxito"
            }
            Fr => {
                "FFmpeg s'est arrêté {missing}s avant les {duration}s de la source tout en signalant une réussite"
            }
            De => {
                "FFmpeg endete {missing}s vor den {duration}s der Quelle und meldete dennoch Erfolg"
            }
            Zh => "FFmpeg 比源的 {duration} 秒提前 {missing} 秒结束，却报告成功",
        },
        Msg::ErrFfmpegFailed => match lang {
            En => "FFmpeg failed ({status})",
            It => "FFmpeg non riuscito ({status})",
            Es => "FFmpeg ha fallado ({status})",
            Fr => "Échec de FFmpeg ({status})",
            De => "FFmpeg fehlgeschlagen ({status})",
            Zh => "FFmpeg 失败（{status}）",
        },
        Msg::ErrPathNotUtf8 => match lang {
            En => "The file path is not valid UTF-8: {path}",
            It => "Il percorso del file non è UTF-8 valido: {path}",
            Es => "La ruta del archivo no es UTF-8 válido: {path}",
            Fr => "Le chemin du fichier n'est pas de l'UTF-8 valide : {path}",
            De => "Der Dateipfad ist kein gültiges UTF-8: {path}",
            Zh => "文件路径不是有效的 UTF-8：{path}",
        },
        Msg::ErrEncodePanicked => match lang {
            En => "Encoding crashed on {path}",
            It => "La codifica si è interrotta su {path}",
            Es => "La codificación ha fallado en {path}",
            Fr => "L'encodage a planté sur {path}",
            De => "Die Kodierung ist bei {path} abgestürzt",
            Zh => "编码在 {path} 上崩溃",
        },
        Msg::Browse => match lang {
            En => "Browse…",
            It => "Sfoglia…",
            Es => "Examinar…",
            Fr => "Parcourir…",
            De => "Durchsuchen…",
            Zh => "浏览…",
        },
        Msg::DeleteSourceWarning => match lang {
            En => {
                "Permanent: after video quality passes, the source is deleted. Audio, subtitles and metadata are not quality-checked."
            }
            It => {
                "Permanente: superato il controllo qualità video, la sorgente viene eliminata. Audio, sottotitoli e metadati non vengono verificati."
            }
            Es => {
                "Permanente: tras superar la calidad de video, se elimina el origen. Audio, subtítulos y metadatos no se verifican."
            }
            Fr => {
                "Permanent : après validation de la qualité vidéo, la source est supprimée. Audio, sous-titres et métadonnées ne sont pas vérifiés."
            }
            De => {
                "Dauerhaft: Nach bestandener Videoqualitätsprüfung wird die Quelle gelöscht. Audio, Untertitel und Metadaten werden nicht geprüft."
            }
            Zh => "永久操作：视频质量检查通过后将删除源文件。音频、字幕和元数据不会进行质量检查。",
        },
        Msg::RemoveRipPrompt => match lang {
            En => "Remove this job? Its ripped disc file will be deleted.",
            It => "Rimuovere questo lavoro? Il file estratto dal disco verrà eliminato.",
            Es => "¿Quitar este trabajo? Se eliminará el archivo extraído del disco.",
            Fr => "Retirer cette tâche ? Le fichier extrait du disque sera supprimé.",
            De => "Diesen Auftrag entfernen? Die von der Disc ausgelesene Datei wird gelöscht.",
            Zh => "移除此任务？从光盘翻录的文件将被删除。",
        },
        Msg::ClearFinishedRipPrompt => match lang {
            En => "Clear finished jobs? Ripped disc files among them will be deleted.",
            It => {
                "Rimuovere i lavori completati? I file estratti dal disco tra questi verranno eliminati."
            }
            Es => {
                "¿Quitar los trabajos terminados? Se eliminarán los archivos extraídos del disco entre ellos."
            }
            Fr => {
                "Retirer les tâches terminées ? Les fichiers extraits du disque parmi elles seront supprimés."
            }
            De => {
                "Abgeschlossene Aufträge entfernen? Darunter befindliche, von der Disc ausgelesene Dateien werden gelöscht."
            }
            Zh => "清除已完成的任务？其中从光盘翻录的文件将被删除。",
        },
        Msg::DaemonVersionMismatch => match lang {
            En => {
                "The running daemon is version {daemon}, this TUI is {tui}. Run `av1converter --restart`."
            }
            It => {
                "Il daemon in esecuzione è la versione {daemon}, questa TUI è la {tui}. Esegui `av1converter --restart`."
            }
            Es => {
                "El daemon en ejecución es la versión {daemon}, esta TUI es la {tui}. Ejecuta `av1converter --restart`."
            }
            Fr => {
                "Le daemon en cours d'exécution est en version {daemon}, cette TUI est en {tui}. Lancez `av1converter --restart`."
            }
            De => {
                "Der laufende Daemon hat Version {daemon}, diese TUI hat {tui}. Führe `av1converter --restart` aus."
            }
            Zh => {
                "正在运行的守护进程版本为 {daemon}，此 TUI 版本为 {tui}。请运行 `av1converter --restart`。"
            }
        },
        Msg::DaemonUnreachable => match lang {
            En => "The daemon is running but not answering on {addr}.",
            It => "Il daemon è in esecuzione ma non risponde su {addr}.",
            Es => "El daemon está en ejecución pero no responde en {addr}.",
            Fr => "Le daemon est en cours d'exécution mais ne répond pas sur {addr}.",
            De => "Der Daemon läuft, antwortet aber nicht auf {addr}.",
            Zh => "守护进程正在运行，但在 {addr} 上没有响应。",
        },
        Msg::DaemonUnreachableRetrying => match lang {
            En => "Daemon unreachable, retrying…",
            It => "Daemon non raggiungibile, nuovo tentativo…",
            Es => "Daemon inaccesible, reintentando…",
            Fr => "Daemon injoignable, nouvelle tentative…",
            De => "Daemon nicht erreichbar, neuer Versuch…",
            Zh => "无法连接守护进程，正在重试…",
        },
        Msg::DaemonTokenRejected => match lang {
            En => {
                "The daemon rejected this TUI's access token. Check `daemon.auth_token` in config.toml."
            }
            It => {
                "Il daemon ha rifiutato il token di accesso di questa TUI. Controlla `daemon.auth_token` in config.toml."
            }
            Es => {
                "El daemon rechazó el token de acceso de esta TUI. Revisa `daemon.auth_token` en config.toml."
            }
            Fr => {
                "Le daemon a refusé le jeton d'accès de cette TUI. Vérifiez `daemon.auth_token` dans config.toml."
            }
            De => {
                "Der Daemon hat das Zugriffstoken dieser TUI abgelehnt. Prüfe `daemon.auth_token` in config.toml."
            }
            Zh => "守护进程拒绝了此 TUI 的访问令牌。请检查 config.toml 中的 `daemon.auth_token`。",
        },
        Msg::JobRemovedByDaemon => match lang {
            En => "This job is no longer in the daemon's queue.",
            It => "Questo lavoro non è più nella coda del daemon.",
            Es => "Este trabajo ya no está en la cola del daemon.",
            Fr => "Cette tâche n'est plus dans la file du daemon.",
            De => "Dieser Auftrag ist nicht mehr in der Warteschlange des Daemons.",
            Zh => "此任务已不在守护进程的队列中。",
        },
        Msg::TracksNotConfirmed => match lang {
            En => {
                "Track changes not applied yet. Open the file again and press Enter to apply them."
            }
            It => {
                "Modifiche alle tracce non ancora applicate. Riapri il file e premi Invio per applicarle."
            }
            Es => {
                "Los cambios de pistas aún no se han aplicado. Vuelve a abrir el archivo y pulsa Enter para aplicarlos."
            }
            Fr => {
                "Les modifications des pistes ne sont pas encore appliquées. Rouvrez le fichier et appuyez sur Entrée."
            }
            De => "Spuränderungen noch nicht übernommen. Datei erneut öffnen und Enter drücken.",
            Zh => "轨道更改尚未应用。请重新打开该文件并按 Enter 应用。",
        },
        Msg::NoAudioSelected => match lang {
            En => "No audio selected: the output will be silent.",
            It => "Nessun audio selezionato: il file di output sarà muto.",
            Es => "Sin audio seleccionado: la salida no tendrá sonido.",
            Fr => "Aucune piste audio sélectionnée : la sortie sera muette.",
            De => "Keine Audiospur ausgewählt: Die Ausgabe hat keinen Ton.",
            Zh => "未选择音频：输出文件将没有声音。",
        },
        Msg::DaemonRestartedEditDiscarded => match lang {
            En => "The daemon restarted; the track selection was discarded.",
            It => "Il daemon è stato riavviato; la selezione delle tracce è stata scartata.",
            Es => "El daemon se reinició; se descartó la selección de pistas.",
            Fr => "Le daemon a redémarré ; la sélection des pistes a été abandonnée.",
            De => "Der Daemon wurde neu gestartet; die Spurauswahl wurde verworfen.",
            Zh => "守护进程已重启；音轨选择已被丢弃。",
        },
        Msg::DaemonRequestFailed => match lang {
            En => "The daemon did not answer: {error}",
            It => "Il daemon non ha risposto: {error}",
            Es => "El daemon no respondió: {error}",
            Fr => "Le daemon n'a pas répondu : {error}",
            De => "Der Daemon hat nicht geantwortet: {error}",
            Zh => "守护进程没有响应：{error}",
        },
        Msg::HostSettingsReadOnly => match lang {
            En => "Host settings are read-only: the daemon sees this TUI as a remote client.",
            It => {
                "Le impostazioni dell'host sono di sola lettura: il daemon vede questa TUI come un client remoto."
            }
            Es => {
                "Los ajustes del host son de solo lectura: el daemon ve esta TUI como un cliente remoto."
            }
            Fr => {
                "Les paramètres de l'hôte sont en lecture seule : le daemon voit cette TUI comme un client distant."
            }
            De => {
                "Host-Einstellungen sind schreibgeschützt: Der Daemon sieht diese TUI als entfernten Client."
            }
            Zh => "主机设置为只读：守护进程将此 TUI 视为远程客户端。",
        },
        Msg::DepsTitle => match lang {
            En => "Dependencies",
            It => "Dipendenze",
            Es => "Dependencias",
            Fr => "Dépendances",
            De => "Abhängigkeiten",
            Zh => "依赖项",
        },
        Msg::DepFfmpeg => match lang {
            En => "FFmpeg & FFprobe (8.0+)",
            It => "FFmpeg e FFprobe (8.0+)",
            Es => "FFmpeg y FFprobe (8.0+)",
            Fr => "FFmpeg et FFprobe (8.0+)",
            De => "FFmpeg und FFprobe (8.0+)",
            Zh => "FFmpeg 和 FFprobe（8.0+）",
        },
        Msg::DepHevc => match lang {
            En => "HEVC (H.265) decoder",
            It => "Decodificatore HEVC (H.265)",
            Es => "Decodificador HEVC (H.265)",
            Fr => "Décodeur HEVC (H.265)",
            De => "HEVC (H.265)-Decoder",
            Zh => "HEVC (H.265) 解码器",
        },
        Msg::DepH264 => match lang {
            En => "H.264 decoder",
            It => "Decodificatore H.264",
            Es => "Decodificador H.264",
            Fr => "Décodeur H.264",
            De => "H.264-Decoder",
            Zh => "H.264 解码器",
        },
        Msg::DepVc1 => match lang {
            En => "VC-1 decoder",
            It => "Decodificatore VC-1",
            Es => "Decodificador VC-1",
            Fr => "Décodeur VC-1",
            De => "VC-1-Decoder",
            Zh => "VC-1 解码器",
        },
        Msg::DepSvtAv1 => match lang {
            En => "SVT-AV1 encoder",
            It => "Codificatore SVT-AV1",
            Es => "Codificador SVT-AV1",
            Fr => "Encodeur SVT-AV1",
            De => "SVT-AV1-Encoder",
            Zh => "SVT-AV1 编码器",
        },
        Msg::DepVmaf => match lang {
            En => "VMAF verification",
            It => "Verifica VMAF",
            Es => "Verificación VMAF",
            Fr => "Vérification VMAF",
            De => "VMAF-Prüfung",
            Zh => "VMAF 验证",
        },
        Msg::DepOpus => match lang {
            En => "Opus audio transcoding",
            It => "Transcodifica audio Opus",
            Es => "Transcodificación de audio Opus",
            Fr => "Transcodification audio Opus",
            De => "Opus-Audio-Transkodierung",
            Zh => "Opus 音频转码",
        },
        Msg::DepLibplacebo => match lang {
            En => "libplacebo (DV profile 5 tone-mapping)",
            It => "libplacebo (tone-mapping DV profilo 5)",
            Es => "libplacebo (mapeo de tono DV perfil 5)",
            Fr => "libplacebo (mappage des tons DV profil 5)",
            De => "libplacebo (DV-Profil-5-Tonmapping)",
            Zh => "libplacebo（DV 配置文件 5 色调映射）",
        },
        Msg::DepMakemkv => match lang {
            En => "MakeMKV (disc ripping)",
            It => "MakeMKV (rippaggio dischi)",
            Es => "MakeMKV (extracción de discos)",
            Fr => "MakeMKV (extraction de disques)",
            De => "MakeMKV (Disc-Ripping)",
            Zh => "MakeMKV（光盘抓取）",
        },
        Msg::DepInstalled => match lang {
            En => "Installed",
            It => "Installato",
            Es => "Instalado",
            Fr => "Installé",
            De => "Installiert",
            Zh => "已安装",
        },
        Msg::DepMissing => match lang {
            En => "Missing",
            It => "Mancante",
            Es => "Ausente",
            Fr => "Manquant",
            De => "Fehlt",
            Zh => "缺失",
        },
        Msg::DepCopyCommand => match lang {
            En => "Copy command",
            It => "Copia comando",
            Es => "Copiar comando",
            Fr => "Copier la commande",
            De => "Befehl kopieren",
            Zh => "复制命令",
        },
        Msg::DepCopied => match lang {
            En => "Command copied to the clipboard",
            It => "Comando copiato negli appunti",
            Es => "Comando copiado al portapapeles",
            Fr => "Commande copiée dans le presse-papiers",
            De => "Befehl in die Zwischenablage kopiert",
            Zh => "命令已复制到剪贴板",
        },
        Msg::DepNoCommand => match lang {
            En => "No one-line install on this platform — see the documentation",
            It => {
                "Nessuna installazione a riga singola su questa piattaforma — vedi la documentazione"
            }
            Es => "No hay instalación de una línea en esta plataforma — consulta la documentación",
            Fr => "Pas d'installation en une ligne sur cette plateforme — voir la documentation",
            De => "Keine Einzeilen-Installation auf dieser Plattform — siehe Dokumentation",
            Zh => "此平台没有一键安装命令 — 请参阅文档",
        },
        Msg::TerminalTooSmall => match lang {
            En => "Terminal too small. Resize to at least {w} × {h}. Press q to quit.",
            It => {
                "Terminale troppo piccolo. Ridimensionalo ad almeno {w} × {h}. Premi q per uscire."
            }
            Es => "Terminal demasiado pequeño. Ajústalo al menos a {w} × {h}. Pulsa q para salir.",
            Fr => {
                "Terminal trop petit. Redimensionnez-le à au moins {w} × {h}. Appuyez sur q pour quitter."
            }
            De => "Terminal zu klein. Auf mindestens {w} × {h} vergrößern. q zum Beenden drücken.",
            Zh => "终端太小。请调整到至少 {w} × {h}。按 q 退出。",
        },
    }
}

/// Get quality description for VMAF score
pub fn quality_description(lang: Language, score: f64) -> &'static str {
    let msg = if score >= 95.0 {
        Msg::QualExcellent
    } else if score >= 90.0 {
        Msg::QualVeryGood
    } else if score >= 85.0 {
        Msg::QualGood
    } else if score >= 80.0 {
        Msg::QualFair
    } else if score >= 70.0 {
        Msg::QualPoor
    } else {
        Msg::QualBad
    };
    t(lang, msg)
}

#[cfg(test)]
mod tests {
    use super::{Language, Msg, t};

    /// Every message the app can display. The coverage tests walk this list;
    /// a new variant must be added here to be checked.
    const ALL_MESSAGES: &[Msg] = &[
        Msg::Retry,
        Msg::RetryAll,
        Msg::RetryRefused,
        Msg::ErrJobNotEncoding,
        Msg::SkipFile,
        Msg::SkipFilePrompt,
        Msg::CopyPath,
        Msg::PathCopied,
        Msg::FinishedWithErrors,
        Msg::ApplyRemainingPrompt,
        Msg::ApplyRemainingDiffers,
        Msg::ValueNone,
        Msg::DescRateFactorAuto,
        Msg::ValueNotSet,
        Msg::ValueUnrestricted,
        Msg::ValueAutomatic,
        Msg::ValueSystemTemp,
        Msg::ValueAllTracks,
        Msg::DescLanguage,
        Msg::DescEncoder,
        Msg::DescBorders,
        Msg::DescSvtPreset,
        Msg::DescNvencPreset,
        Msg::DescQualityPreset,
        Msg::DescVmafEnabled,
        Msg::DescVmafThreshold,
        Msg::DescRateFactor,
        Msg::DescFilmGrain,
        Msg::DescOutputSuffix,
        Msg::DescOutputContainer,
        Msg::DescSameDirectory,
        Msg::DescOutputDirectory,
        Msg::DescTrackLanguages,
        Msg::DescSelectAllFallback,
        Msg::DescAudioMode,
        Msg::DescOpusBitrate,
        Msg::DescSkipOpus,
        Msg::DescCrop,
        Msg::DescDeinterlace,
        Msg::DescDiscRipsOnly,
        Msg::DescBindAddress,
        Msg::DescPort,
        Msg::DescBrowseRoot,
        Msg::DescAccessToken,
        Msg::InsecureLanWarning,
        Msg::DescBehindProxy,
        Msg::DescMakemkvconPath,
        Msg::DescStagingDirectory,
        Msg::EditValue,
        Msg::InvalidNumber,
        Msg::InvalidWholeNumber,
        Msg::NextSection,
        Msg::PreviousSection,
        Msg::ShowHidden,
        Msg::HideHidden,
        Msg::Search,
        Msg::RemoveFromList,
        Msg::WorkContinues,
        Msg::FinishingRequests,
        Msg::ExitAppAllPrompt,
        Msg::Help,
        Msg::HelpShiftNote,
        Msg::FirstLast,
        Msg::TenRows,
        Msg::Navigate,
        Msg::MoveUp,
        Msg::Select,
        Msg::Proceed,
        Msg::Back,
        Msg::Toggle,
        Msg::Quit,
        Msg::Continue,
        Msg::Cancel,
        Msg::Confirm,
        Msg::NewConversion,
        Msg::Adjust,
        Msg::EditText,
        Msg::Save,
        Msg::SwitchPanel,
        Msg::SwitchMode,
        Msg::AllAudio,
        Msg::AllSubs,
        Msg::CopyTracks,
        Msg::ToOpus,
        Msg::AllOpus,
        Msg::AddToQueue,
        Msg::AlreadyOpus,
        Msg::SubtitleNotIncluded,
        Msg::OpusUnavailable,
        Msg::AudioMode,
        Msg::OpusBitratePerChannel,
        Msg::SkipAlreadyOpus,
        Msg::OpenFolderAction,
        Msg::SelectThisFolder,
        Msg::SelectCurrentFolder,
        Msg::SwitchFile,
        Msg::Cancelling,
        Msg::MenuTitle,
        Msg::AppTitle,
        Msg::Connected,
        Msg::Disconnected,
        Msg::QueueEmpty,
        Msg::SelectedFile,
        Msg::Session,
        Msg::DiscActivity,
        Msg::VerificationFailed,
        Msg::HomeOpenFile,
        Msg::HomeOpenFolder,
        Msg::HomeOpenFolderRecursive,
        Msg::HomeRipDisc,
        Msg::DiscSelectDrive,
        Msg::DiscSelectTitles,
        Msg::DiscNothingSelected,
        Msg::DiscOpenFolder,
        Msg::DiscSelectFolder,
        Msg::DiscScanThisFolder,
        Msg::DiscScanThisImage,
        Msg::DiscScanning,
        Msg::DiscDiscovering,
        Msg::DiscNoTitles,
        Msg::DiscRipAction,
        Msg::DiscChapterCount,
        Msg::StatusRipping,
        Msg::DiscNotInstalled,
        Msg::DiscNoDrive,
        Msg::DiscDriveEmpty,
        Msg::DiscPermissionDenied,
        Msg::DiscKeyExpired,
        Msg::DiscUnreadable,
        Msg::DiscInsufficientSpace,
        Msg::DiscChanged,
        Msg::DiscNoDestination,
        Msg::DiscNotADiscFolder,
        Msg::DiscFailedPrefix,
        Msg::Configuration,
        Msg::EncoderLabel,
        Msg::VmafDisabled,
        Msg::VmafEnabledOpen,
        Msg::DepsNotAvailable,
        Msg::CurrentDirectory,
        Msg::SelectVideoFile,
        Msg::SelectFolder,
        Msg::SelectedCount,
        Msg::NoVideoFiles,
        Msg::ScanningFiles,
        Msg::ConfirmSelection,
        Msg::Files,
        Msg::FilesSelectedCount,
        Msg::FileLabel,
        Msg::ResolutionLabel,
        Msg::TypeLabel,
        Msg::ModeLabel,
        Msg::OutputFileLabel,
        Msg::RemuxOnly,
        Msg::EncodeVideo,
        Msg::VideoInfo,
        Msg::ScrollDetails,
        Msg::DiscOperationRunning,
        Msg::DetectingEncoder,
        Msg::AudioTracks,
        Msg::SubtitleTracks,
        Msg::SpaceToToggle,
        Msg::ForcedTag,
        Msg::Unknown,
        Msg::DvDialogTitle,
        Msg::DvDialogPrompt,
        Msg::DvOptionKeep,
        Msg::DvOptionKeepDesc,
        Msg::DvOptionHdr10,
        Msg::DvOptionHdr10Desc,
        Msg::DvP5Warning,
        Msg::DvRecommended,
        Msg::DvRequiresSvt,
        Msg::DvModeHelp,
        Msg::DvKeptTag,
        Msg::DvConvertedTag,
        Msg::UseRecommended,
        Msg::AnalyzingFilesTitle,
        Msg::Encoding,
        Msg::ConversionQueue,
        Msg::Waiting,
        Msg::Complete,
        Msg::StatusAnalyzing,
        Msg::StatusConfiguring,
        Msg::StatusReady,
        Msg::StatusVerifying,
        Msg::StatusSearching,
        Msg::StatusDone,
        Msg::Elapsed,
        Msg::Eta,
        Msg::Cancelled,
        Msg::Error,
        Msg::ConversionComplete,
        Msg::Success,
        Msg::QualityWarning,
        Msg::SourceLabel,
        Msg::OutputLabel,
        Msg::ReductionLabel,
        Msg::SizeIncrease,
        Msg::SourceFileDeleted,
        Msg::SourceKept,
        Msg::KeepDvConverted,
        Msg::KeepAudioTranscoded,
        Msg::KeepSubtitleChanged,
        Msg::KeepDvProfile7,
        Msg::KeepChromaOrBitDepth,
        Msg::KeepStreamsUnchecked,
        Msg::KeepExtraStreams,
        Msg::KeepAttachments,
        Msg::KeepCancelled,
        Msg::KeepOutputChanged,
        Msg::KeepFlushFailed,
        Msg::KeepSymlink,
        Msg::KeepSourceChanged,
        Msg::KeepDeleteFailed,
        Msg::KeepLedgerUnwritable,
        Msg::KeepPictureProcessed,
        Msg::KeepHdr10PlusDropped,
        Msg::TimeLabel,
        Msg::ResultTitle,
        Msg::Summary,
        Msg::Results,
        Msg::Converted,
        Msg::Skipped,
        Msg::Errors,
        Msg::TotalSpaceSaved,
        Msg::TotalSpaceIncreased,
        Msg::TotalTime,
        Msg::ThresholdLabel,
        Msg::SourceDeletedTag,
        Msg::SourceKeptTag,
        Msg::QualExcellent,
        Msg::QualVeryGood,
        Msg::QualGood,
        Msg::QualFair,
        Msg::QualPoor,
        Msg::QualBad,
        Msg::CancelEncodingTitle,
        Msg::CancelEncodingPrompt,
        Msg::CancelDiscTitle,
        Msg::CancelDiscPrompt,
        Msg::ExitAppTitle,
        Msg::ExitAppPrompt,
        Msg::ExitAppUnsavedPrompt,
        Msg::DiscardConfigTitle,
        Msg::DiscardConfigPrompt,
        Msg::CancelAnalysisTitle,
        Msg::CancelAnalysisPrompt,
        Msg::FinishResetPrompt,
        Msg::Yes,
        Msg::No,
        Msg::Settings,
        Msg::SavedExclaim,
        Msg::UnsavedChanges,
        Msg::InvalidAddress,
        Msg::InvalidPort,
        Msg::InvalidContainer,
        Msg::InvalidAuthToken,
        Msg::OutputDirectoryMissing,
        Msg::OutputDirectoryInvalid,
        Msg::BrowseRootRequired,
        Msg::QueueUnreadable,
        Msg::BrowseRootInvalid,
        Msg::StagingDirectoryInvalid,
        Msg::MakemkvconInvalid,
        Msg::TokenTooShort,
        Msg::OutputDirectoryOutsideBrowseRoot,
        Msg::SettingsRestoreFailed,
        Msg::BrowseRootExcludesJobs,
        Msg::QueuedRipsNeedOutputDirectory,
        Msg::QueuedRipsPinStagingDirectory,
        Msg::ThresholdTooLowToDelete,
        Msg::CfgGroupTracks,
        Msg::CfgGroupDisc,
        Msg::CfgVmafThreshold,
        Msg::CfgVmafEnabled,
        Msg::CfgDeleteSource,
        Msg::CfgCrfMode,
        Msg::CrfModeFixed,
        Msg::CrfModeAuto,
        Msg::CrfModeHint,
        Msg::CfgSvtPreset,
        Msg::CfgNvencPreset,
        Msg::CfgQualityPreset,
        Msg::QpLow,
        Msg::QpMedium,
        Msg::QpHigh,
        Msg::QpCustom,
        Msg::CfgRfSd,
        Msg::CfgRfHd,
        Msg::CfgRfFullHd,
        Msg::CfgRfFullHdHdr,
        Msg::CfgRfFullHdDv,
        Msg::CfgRfUhd,
        Msg::CfgRfUhdHdr,
        Msg::CfgRfUhdDv,
        Msg::CfgFilmGrain,
        Msg::CfgQsvQuality,
        Msg::CfgAmfQuality,
        Msg::EncoderSvtAv1,
        Msg::VmafMinScore,
        Msg::CfgOutputSuffix,
        Msg::CfgOutputContainer,
        Msg::CfgSameDirectory,
        Msg::CfgAudioLanguages,
        Msg::CfgSubtitleLanguages,
        Msg::CfgLanguage,
        Msg::GroupAppearance,
        Msg::CfgTheme,
        Msg::ThemePreview,
        Msg::ThemeHint,
        Msg::CfgIcons,
        Msg::CfgBorders,
        Msg::CfgMotion,
        Msg::BordersRounded,
        Msg::BordersPlain,
        Msg::IconsHint,
        Msg::MotionHint,
        Msg::AppearanceLoadFailed,
        Msg::AppearanceSaveFailed,
        Msg::AppearanceOnlySaved,
        Msg::SettingsSavePending,
        Msg::CfgDaemonAutostart,
        Msg::CfgDaemonAutostartHint,
        Msg::CfgDaemonBindAddress,
        Msg::CfgDaemonPort,
        Msg::CfgDaemonBrowseRoot,
        Msg::CfgMakemkvconPath,
        Msg::CfgStagingDirectory,
        Msg::CfgCrop,
        Msg::CfgDeinterlace,
        Msg::CfgInverseTelecine,
        Msg::CfgDiscRipsOnly,
        Msg::CfgDeleteProcessedSource,
        Msg::DeleteProcessedSourceWarning,
        Msg::CfgDeleteHdr10PlusSource,
        Msg::DeleteHdr10PlusSourceWarning,
        Msg::Hdr10PlusDroppedHint,
        Msg::InverseTelecineHint,
        Msg::CfgDaemonAuthToken,
        Msg::CfgDaemonAllowInsecureLan,
        Msg::CfgDaemonBehindProxy,
        Msg::DaemonLegacyConsent,
        Msg::DaemonManualLan,
        Msg::DaemonListening,
        Msg::DaemonPublicHttp,
        Msg::DaemonPublicHttpRefused,
        Msg::DaemonTokenGenerated,
        Msg::EncoderUnavailable,
        Msg::ConfigUnreadableRefused,
        Msg::DaemonShuttingDown,
        Msg::DaemonStarted,
        Msg::DaemonStartFailed,
        Msg::DaemonAlreadyRunning,
        Msg::DaemonRefusedTuiEncoding,
        Msg::DaemonRunning,
        Msg::DaemonNotRunning,
        Msg::DaemonStopped,
        Msg::DaemonStopFailed,
        Msg::DaemonStopHint,
        Msg::DaemonServiceInstalled,
        Msg::DaemonServiceStillStarting,
        Msg::DaemonServiceUninstalled,
        Msg::DaemonServiceFailed,
        Msg::DaemonServiceUnsupported,
        Msg::DaemonServiceLingerHint,
        Msg::DaemonAutostartOn,
        Msg::DaemonAutostartOff,
        Msg::ClearFinished,
        Msg::SelectFolderRecursive,
        Msg::TracksTitle,
        Msg::TracksLocked,
        Msg::ApplyRemaining,
        Msg::TracksApplied,
        Msg::SelectAll,
        Msg::ClearAll,
        Msg::RemovedFinished,
        Msg::NothingAdded,
        Msg::RemoveFromQueue,
        Msg::GroupGeneral,
        Msg::GroupQuality,
        Msg::GroupPerformance,
        Msg::GroupOutput,
        Msg::GroupAudio,
        Msg::GroupDaemon,
        Msg::GroupVideo,
        Msg::PictureCropped,
        Msg::PictureDeinterlaced,
        Msg::PictureInverseTelecined,
        Msg::GroupRateFactors,
        Msg::CfgOutputDirectory,
        Msg::CfgSelectAllFallback,
        Msg::CfgAudioModeOpus,
        Msg::RestartRequired,
        Msg::DeleteSourceWarning,
        Msg::BackToQueue,
        Msg::ConfirmTracks,
        Msg::ErrOutsideBrowseRoot,
        Msg::ErrPathMissing,
        Msg::ErrNotVideoFile,
        Msg::ErrNotDirectory,
        Msg::ErrReadDirectory,
        Msg::ErrJobEncoding,
        Msg::ErrJobNotEditable,
        Msg::ErrJobRipping,
        Msg::ErrScanRunning,
        Msg::ErrScanDiscFirst,
        Msg::ErrAutostartLocalOnly,
        Msg::ErrIo,
        Msg::ErrAnalysisFailed,
        Msg::ErrConfigFailed,
        Msg::ErrVmafFailed,
        Msg::ErrParseFailed,
        Msg::ErrCommandFailed,
        Msg::ErrAnalysisPanicked,
        Msg::ErrNoVideoStream,
        Msg::ErrMissingDecoder,
        Msg::ErrSourceChangedSinceAnalysis,
        Msg::ErrSourceChangedWhilePreparing,
        Msg::ErrSourceHoldFailed,
        Msg::ErrOutputIsInput,
        Msg::ErrOutputExists,
        Msg::ErrOutputAppeared,
        Msg::ErrEncodeShort,
        Msg::ErrFfmpegFailed,
        Msg::ErrPathNotUtf8,
        Msg::ErrEncodePanicked,
        Msg::Browse,
        Msg::RemoveRipPrompt,
        Msg::ClearFinishedRipPrompt,
        Msg::TerminalTooSmall,
        Msg::DaemonVersionMismatch,
        Msg::DaemonUnreachable,
        Msg::DaemonUnreachableRetrying,
        Msg::DaemonTokenRejected,
        Msg::JobRemovedByDaemon,
        Msg::TracksNotConfirmed,
        Msg::NoAudioSelected,
        Msg::DaemonRestartedEditDiscarded,
        Msg::DaemonRequestFailed,
        Msg::HostSettingsReadOnly,
        Msg::DepsTitle,
        Msg::DepFfmpeg,
        Msg::DepHevc,
        Msg::DepH264,
        Msg::DepVc1,
        Msg::DepSvtAv1,
        Msg::DepVmaf,
        Msg::DepOpus,
        Msg::DepLibplacebo,
        Msg::DepMakemkv,
        Msg::DepInstalled,
        Msg::DepMissing,
        Msg::DepCopyCommand,
        Msg::DepCopied,
        Msg::DepNoCommand,
    ];

    /// Every message resolves to a non-empty string in every language.
    #[test]
    fn every_message_is_translated() {
        for msg in ALL_MESSAGES {
            for &lang in &Language::ALL {
                assert!(
                    !t(lang, *msg).trim().is_empty(),
                    "{msg:?} is empty in {lang:?}"
                );
            }
        }
    }

    /// No message points to a browser.
    #[test]
    fn no_message_points_to_a_browser() {
        const BROWSER_WORDS: &[&str] = &[
            "browser",
            "Browser",
            "navigatore",
            "navegador",
            "navigateur",
            "浏览器",
        ];
        for msg in ALL_MESSAGES {
            for &lang in &Language::ALL {
                let text = t(lang, *msg);
                for word in BROWSER_WORDS {
                    assert!(
                        !text.contains(word),
                        "{msg:?} points to a browser in {lang:?}: {text}"
                    );
                }
            }
        }
    }

    /// Every translation keeps the placeholders the caller substitutes.
    #[test]
    fn placeholders_survive_every_translation() {
        for msg in ALL_MESSAGES {
            let english = placeholders(t(Language::English, *msg));
            if english.is_empty() {
                continue;
            }
            for &lang in &Language::ALL {
                let mut theirs = placeholders(t(lang, *msg));
                let mut ours = english.clone();
                theirs.sort_unstable();
                ours.sort_unstable();
                assert_eq!(
                    ours, theirs,
                    "{msg:?} has placeholders {theirs:?} in {lang:?}, expected {ours:?}"
                );
            }
        }
    }

    /// Every `{…}` group in a string, in order of appearance.
    fn placeholders(text: &str) -> Vec<&str> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else {
                break;
            };
            found.push(&rest[open..=open + close]);
            rest = &rest[open + close + 1..];
        }
        found
    }

    /// The placeholder scanner finds every group and ignores an unclosed one.
    #[test]
    fn placeholders_are_collected_in_order() {
        assert_eq!(placeholders("{a} x {bb} y"), vec!["{a}", "{bb}"]);
        assert_eq!(placeholders("no groups"), Vec::<&str>::new());
        assert_eq!(placeholders("{n} and {open"), vec!["{n}"]);
    }
}
