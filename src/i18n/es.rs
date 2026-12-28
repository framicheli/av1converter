use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Navegar",
        Msg::MoveUp => "Mover arriba",
        Msg::Select => "Seleccionar",
        Msg::Proceed | Msg::Continue => "Continuar",
        Msg::Back => "Atrás",
        Msg::Toggle => "Alternar",
        Msg::Quit => "Salir",
        Msg::Cancel => "Cancelar",
        Msg::Confirm => "Confirmar",
        Msg::NewConversion => "Nueva conversión",
        Msg::Adjust => "Ajustar",
        Msg::EditText => "Editar texto",
        Msg::Save => "Guardar",
        Msg::SwitchPanel => "Cambiar panel",
        Msg::SwitchMode => "Cambiar modo",
        Msg::AllAudio => "Todo el audio",
        Msg::AllSubs => "Todos los subtítulos",
        Msg::CopyTracks => "Copiar",
        Msg::ToOpus => "A Opus",
        Msg::AllOpus => "Todo a Opus",
        Msg::AddToQueue => "Añadir a la cola",
        Msg::AlreadyOpus => "ya es Opus",
        Msg::SubtitleNotIncluded => "no incluido: el contenedor no lo admite",
        Msg::OpusUnavailable => "falta libopus",
        Msg::AudioMode | Msg::AudioTracks => "Pistas de audio",
        Msg::OpusBitratePerChannel => "Opus kbps por canal",
        Msg::SkipAlreadyOpus => "Omitir pistas ya en Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Abrir carpeta",
        Msg::SelectThisFolder => "Seleccionar esta carpeta",
        Msg::SelectCurrentFolder => "Seleccionar la carpeta actual",
        Msg::SwitchFile => "Cambiar archivo",
        Msg::Cancelling => "Cancelando…",
        Msg::MenuTitle => "Menú",
        Msg::AppTitle => "Conversor de video AV1",
        Msg::Connected => "Conectado",
        Msg::Disconnected => "Desconectado",
        Msg::QueueEmpty => "Cola vacía",
        Msg::SelectedFile => "Archivo seleccionado",
        Msg::Session => "Sesión",
        Msg::DiscActivity => "Operación de disco en curso",
        Msg::VerificationFailed => "Falló la verificación",
        Msg::HomeOpenFile => "Abrir archivo de video",
        Msg::HomeOpenFolderRecursive => "Abrir carpeta (recursivo)",
        Msg::HomeRipDisc => "Extraer de DVD / Blu-ray",
        Msg::DiscSelectDrive => "Seleccionar unidad",
        Msg::DiscSelectTitles => "Seleccionar títulos",
        Msg::DiscNothingSelected => "Marca un título con Espacio antes de extraer.",
        Msg::DiscOpenFolder => "Abrir una carpeta de disco…",
        Msg::DiscSelectFolder => "Seleccionar carpeta de disco",
        Msg::DiscScanThisFolder => "Analizar este disco",
        Msg::DiscScanThisImage => "Analizar imagen de disco",
        Msg::DiscScanning => "Analizando el disco…",
        Msg::DiscDiscovering => "Buscando unidades ópticas…",
        Msg::DiscNoTitles => "No se encontraron títulos en este disco",
        Msg::DiscRipAction => "Extraer",
        Msg::DiscChapterCount => "{n} capítulos",
        Msg::StatusRipping => "Extrayendo",
        Msg::DiscNotInstalled => {
            "No se encontró MakeMKV. Instálalo desde makemkv.com o define makemkvcon_path en [disc] dentro de config.toml."
        }
        Msg::DiscNoDrive => "No se encontró ninguna unidad óptica",
        Msg::DiscDriveEmpty => "La unidad está vacía. Inserta un disco e inténtalo de nuevo.",
        Msg::DiscPermissionDenied => {
            "No se pudo abrir la unidad: permiso denegado. En Linux, añade tu usuario al grupo 'cdrom'."
        }
        Msg::DiscKeyExpired => {
            "La clave Blu-ray de MakeMKV ha caducado. Actualízala en MakeMKV; no es un fallo de esta herramienta. Los DVD no se ven afectados."
        }
        Msg::DiscUnreadable => {
            "No se pudo leer el disco. Puede estar dañado, no ser compatible o haber sido expulsado."
        }
        Msg::DiscInsufficientSpace => {
            "No hay espacio suficiente en la carpeta temporal para este título"
        }
        Msg::DiscChanged => "El disco de la unidad no es el que se analizó. Vuelve a analizarlo.",
        Msg::DiscNoDestination => {
            "Define una carpeta de salida en los ajustes antes de extraer: la codificación no puede escribirse en la carpeta temporal."
        }
        Msg::DiscNotADiscFolder => {
            "Eso no es un disco copiado: elige una carpeta que contenga VIDEO_TS o BDMV, o una imagen ISO."
        }
        Msg::DiscFailedPrefix => "MakeMKV informó",
        Msg::Configuration => "Configuración",
        Msg::EncoderLabel => "Codificador",
        Msg::VmafDisabled => "Validación de calidad VMAF desactivada",
        Msg::VmafEnabledOpen => "Validación de calidad VMAF activada (umbral: ",
        Msg::DepsNotAvailable => "Dependencias requeridas no disponibles",
        Msg::CurrentDirectory => "Carpeta actual",
        Msg::SelectVideoFile => "Seleccionar archivo de video",
        Msg::SelectFolder => "Seleccionar carpeta",
        Msg::SelectedCount => "{n} seleccionados",
        Msg::NoVideoFiles => "No se encontraron archivos de video en esta carpeta",
        Msg::ScanningFiles => "Escaneando archivos…",
        Msg::ConfirmSelection => "Confirmar selección",
        Msg::Files => "Archivos",
        Msg::FilesSelectedCount => "{n} archivos seleccionados",
        Msg::FileLabel => "Archivo",
        Msg::ResolutionLabel => "Resolución",
        Msg::TypeLabel => "Tipo",
        Msg::ModeLabel => "Modo",
        Msg::OutputFileLabel => "Archivo de salida",
        Msg::RemuxOnly => "Solo remux (copiar video)",
        Msg::EncodeVideo => "Codificar video (AV1)",
        Msg::VideoInfo => "Información del video",
        Msg::ScrollDetails => "Desplazar detalles",
        Msg::DiscOperationRunning => "Ya hay una operación de disco en curso",
        Msg::DetectingEncoder => "Detectando el codificador AV1…",
        Msg::SubtitleTracks => "Pistas de subtítulos",
        Msg::SpaceToToggle => "Espacio para alternar",
        Msg::ForcedTag => "Forzado",
        Msg::Unknown => "Desconocido",
        Msg::DvDialogTitle => "Fuente Dolby Vision",
        Msg::DvDialogPrompt => "Este archivo contiene Dolby Vision. ¿Cómo debe convertirse?",
        Msg::DvOptionKeep => "AV1 con Dolby Vision (perfil 10)",
        Msg::DvOptionKeepDesc => "Mantiene los metadatos dinámicos en el flujo AV1",
        Msg::DvOptionHdr10 => "AV1 con HDR10 verdadero",
        Msg::DvOptionHdr10Desc => "Elimina la capa DV, mantiene los metadatos estáticos HDR10",
        Msg::DvP5Warning => {
            "El perfil 5 no tiene capa base HDR10: mantener DV requiere un reproductor compatible con DV; HDR10 usa tone mapping en GPU (Vulkan)."
        }
        Msg::DvRecommended => "recomendado",
        Msg::DvRequiresSvt => "El passthrough de Dolby Vision requiere el codificador SVT-AV1",
        Msg::DvModeHelp => "Modo DV",
        Msg::DvKeptTag => "mantenido",
        Msg::DvConvertedTag => "a HDR10",
        Msg::UseRecommended => "Usar la opción recomendada",
        Msg::AnalyzingFilesTitle => "Analizando archivos...",
        Msg::Encoding => "Codificando",
        Msg::ConversionQueue => "Cola de conversión",
        Msg::Waiting => "Esperando...",
        Msg::Complete => "¡Completado!",
        Msg::StatusAnalyzing => "Analizando...",
        Msg::StatusConfiguring => "Esperando pistas",
        Msg::StatusReady => "Listo",
        Msg::StatusVerifying => "Verificando calidad...",
        Msg::StatusSearching => "Buscando CRF...",
        Msg::StatusDone => "Hecho",
        Msg::Elapsed => "Transcurrido",
        Msg::Eta => "ETA",
        Msg::Cancelled => "Cancelado",
        Msg::Error => "Error",
        Msg::ConversionComplete => "¡Conversión completada!",
        Msg::Success => "Éxito",
        Msg::QualityWarning => "Advertencia de calidad",
        Msg::SourceLabel => "Origen",
        Msg::OutputLabel | Msg::GroupOutput => "Salida",
        Msg::ReductionLabel => "Reducción",
        Msg::SizeIncrease => "Aumento de tamaño",
        Msg::SourceFileDeleted => "Archivo de origen eliminado",
        Msg::SourceKept => "Origen conservado",
        Msg::KeepDvConverted => "Dolby Vision se convirtió a HDR10",
        Msg::KeepAudioTranscoded => "el audio se recodificó y VMAF no lo verifica",
        Msg::KeepSubtitleChanged => "una pista de subtítulos seleccionada se convirtió o se omitió",
        Msg::KeepDvProfile7 => "la capa de mejora de Dolby Vision perfil 7 no se conserva",
        Msg::KeepChromaOrBitDepth => {
            "el croma o la profundidad de bits pueden reducirse con la codificación 4:2:0 de 10 bits"
        }
        Msg::KeepStreamsUnchecked => "no se pudieron comprobar las pistas del origen",
        Msg::KeepExtraStreams => "el origen tiene pistas de vídeo o datos que la salida no incluye",
        Msg::KeepAttachments => "las carátulas o los adjuntos no se conservan en la salida",
        Msg::KeepCancelled => "se solicitó la cancelación",
        Msg::KeepOutputChanged => "la salida codificada cambió antes del borrado",
        Msg::KeepFlushFailed => "no se pudo volcar la salida codificada al disco",
        Msg::KeepSymlink => "el origen es un enlace simbólico",
        Msg::KeepSourceChanged => "el origen cambió mientras se ejecutaba el trabajo",
        Msg::KeepDeleteFailed => "no se pudo borrar el origen",
        Msg::KeepLedgerUnwritable => "no se pudo escribir el registro de borrados",
        Msg::KeepPictureProcessed => "la salida se recortó o se desentrelazó",
        Msg::KeepHdr10PlusDropped => "sus metadatos dinámicos HDR10+ no se trasladan a la salida",
        Msg::TimeLabel => "Tiempo",
        Msg::ResultTitle => "Resultado",
        Msg::Summary => "Resumen",
        Msg::Results => "Resultados",
        Msg::Converted => "Convertidos",
        Msg::Skipped => "Omitidos",
        Msg::Errors => "Errores",
        Msg::TotalSpaceSaved => "Espacio total ahorrado",
        Msg::TotalSpaceIncreased => "Aumento total de tamaño",
        Msg::TotalTime => "Tiempo total",
        Msg::ThresholdLabel => "umbral",
        Msg::SourceDeletedTag => "origen eliminado",
        Msg::SourceKeptTag => "origen conservado",
        Msg::QualExcellent => "Excelente",
        Msg::QualVeryGood => "Muy bueno",
        Msg::QualGood => "Bueno",
        Msg::QualFair => "Aceptable",
        Msg::QualPoor => "Pobre",
        Msg::QualBad => "Malo",
        Msg::CancelEncodingTitle => "Cancelar codificación",
        Msg::CancelEncodingPrompt => {
            "¿Cancelar la codificación actual? Los trabajos en espera de codificación también se cancelan."
        }
        Msg::CancelDiscTitle => "Cancelar operación de disco",
        Msg::CancelDiscPrompt => "¿Cancelar el escaneo o la extracción del disco actual?",
        Msg::ExitAppTitle => "Salir de la aplicación",
        Msg::ExitAppPrompt => {
            "Se perderán los archivos o pistas sin confirmar. ¿Salir de todos modos?"
        }
        Msg::ExitAppUnsavedPrompt => "Los ajustes sin guardar se perderán. ¿Salir de todos modos?",
        Msg::DiscardConfigTitle => "Descartar cambios",
        Msg::DiscardConfigPrompt => "Hay cambios sin guardar. ¿Descartarlos y volver al inicio?",
        Msg::CancelAnalysisTitle => "Cancelar análisis",
        Msg::CancelAnalysisPrompt => "¿Cancelar el análisis de los archivos restantes?",
        Msg::FinishResetPrompt => "¿Vaciar la cola y volver a la pantalla de inicio?",
        Msg::Yes => "Sí",
        Msg::No => "No",
        Msg::Settings => "Ajustes",
        Msg::SavedExclaim => "¡Guardado!",
        Msg::UnsavedChanges => "Cambios sin guardar",
        Msg::InvalidAddress => "Introduce una dirección IP válida",
        Msg::InvalidPort => "Introduce un puerto entre 1 y 65535",
        Msg::InvalidContainer => "El contenedor debe ser mkv, mp4 o webm",
        Msg::InvalidAuthToken => {
            "El token de acceso debe usar caracteres ASCII imprimibles, sin espacios"
        }
        Msg::OutputDirectoryMissing => {
            "Guardado, pero la carpeta de salida no existe: las codificaciones y las extracciones de discos que escriben allí fallarán hasta que se cree o se cambie"
        }
        Msg::OutputDirectoryInvalid => "La carpeta de salida debe ser una carpeta existente",
        Msg::BrowseRootRequired => {
            "Se necesita una carpeta base del daemon (daemon.browse_root) para un bind fuera de loopback"
        }
        Msg::QueueUnreadable => {
            "No se pudo leer la cola guardada; su contenido se conservó en {path}"
        }
        Msg::BrowseRootInvalid => "La carpeta base del daemon debe ser una carpeta existente",
        Msg::StagingDirectoryInvalid => {
            "La carpeta temporal de discos debe ser una carpeta existente"
        }
        Msg::MakemkvconInvalid => {
            "La ruta de MakeMKV debe ser un archivo existente llamado makemkvcon o makemkvcon64"
        }
        Msg::TokenTooShort => "El token de acceso debe contener al menos 32 caracteres",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "La carpeta de salida debe ser una carpeta existente dentro de la carpeta base del daemon"
        }
        Msg::SettingsRestoreFailed => {
            "La configuración se rechazó, pero config.toml aún la contiene: no se pudo volver a escribir la anterior"
        }
        Msg::BrowseRootExcludesJobs => {
            "La nueva carpeta base deja fuera uno o más trabajos en cola"
        }
        Msg::QueuedRipsNeedOutputDirectory => {
            "Las extracciones de discos en cola necesitan una carpeta de salida"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "Las extracciones de discos en cola están en la carpeta de preparación actual"
        }
        Msg::ThresholdTooLowToDelete => {
            "Un umbral VMAF de 0 no demuestra nada: súbelo o desactiva el borrado del original"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Pistas",
        Msg::CfgGroupDisc => "Disco",
        Msg::CfgVmafThreshold => "Umbral VMAF",
        Msg::CfgVmafEnabled => "VMAF activado",
        Msg::CfgDeleteSource => "Eliminar origen si VMAF OK",
        Msg::CfgCrfMode => "Selección de CRF",
        Msg::CrfModeFixed => "Fijo",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automático",
        Msg::CrfModeHint => {
            "Automático codifica muestras cortas con varios valores de CRF y elige el más alto que alcanza el umbral VMAF. Una codificación completa que no lo alcanza se repite una vez con un CRF más bajo."
        }
        Msg::CfgSvtPreset => "Preajuste SVT-AV1",
        Msg::CfgNvencPreset => "Preajuste NVENC",
        Msg::CfgQualityPreset => "Preajuste de calidad",
        Msg::QpLow => "Baja",
        Msg::QpMedium => "Media",
        Msg::QpHigh => "Alta",
        Msg::QpCustom => "Personalizado",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Grano de película",
        Msg::CfgQsvQuality => "Calidad QSV",
        Msg::CfgAmfQuality => "Calidad AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (software)",
        Msg::VmafMinScore => "(mín {score})",
        Msg::CfgOutputSuffix => "Sufijo de salida",
        Msg::CfgOutputContainer => "Contenedor de salida",
        Msg::CfgSameDirectory => "Salida en la misma carpeta",
        Msg::CfgAudioLanguages => "Idiomas de audio preferidos",
        Msg::CfgSubtitleLanguages => "Idiomas de subtítulos preferidos",
        Msg::CfgLanguage => "Idioma",
        Msg::GroupAppearance => "Apariencia",
        Msg::CfgTheme => "Tema",
        Msg::ThemePreview => "Vista previa del tema",
        Msg::ThemeHint => {
            "←/→ muestra la vista previa. El tema se guarda en tu cuenta, no en el servicio."
        }
        Msg::CfgIcons => "Iconos",
        Msg::CfgBorders => "Bordes",
        Msg::CfgMotion => "Animar la actividad",
        Msg::BordersRounded => "Redondeados",
        Msg::BordersPlain => "Simples",
        Msg::IconsHint => {
            "Nerd Font necesita una fuente modificada en esta terminal. ASCII también simplifica los bordes y la puntuación."
        }
        Msg::MotionHint => "Anima el trabajo sin porcentaje, como el análisis y la verificación.",
        Msg::AppearanceLoadFailed => {
            "No se pudo cargar appearance.toml. Se usa la apariencia predeterminada."
        }
        Msg::AppearanceSaveFailed => {
            "No se pudo guardar appearance.toml. No se enviaron ajustes al servicio: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Apariencia guardada localmente. Ajustes del servicio sin confirmar: {error}"
        }
        Msg::SettingsSavePending => {
            "Guardado en curso. Vuelve a intentarlo cuando responda el servicio."
        }
        Msg::CfgDaemonAutostart => "Ejecutar al iniciar sesión",
        Msg::CfgDaemonAutostartHint => {
            "Inicia el daemon al iniciar sesión para reanudar la cola sin abrir la TUI. Se aplica al instante, sin guardar."
        }
        Msg::CfgDaemonBindAddress => "Dirección de escucha del daemon",
        Msg::CfgDaemonPort => "Puerto del daemon",
        Msg::CfgDaemonBrowseRoot => "Carpeta base del daemon",
        Msg::CfgMakemkvconPath => "Ejecutable de MakeMKV",
        Msg::CfgStagingDirectory => "Carpeta temporal de discos",
        Msg::CfgCrop => "Recortar bandas negras",
        Msg::CfgDeinterlace => "Desentrelazar",
        Msg::CfgInverseTelecine => "Telecine inverso",
        Msg::CfgDiscRipsOnly => "Recortar/desentrelazar solo discos",
        Msg::CfgDeleteProcessedSource => "Eliminar orígenes recortados/desentrelazados",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF compara con el origen recortado o desentrelazado de la misma forma: no puede demostrar que el recorte o el desentrelazado fueran correctos."
        }
        Msg::CfgDeleteHdr10PlusSource => "Eliminar orígenes HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "La salida AV1 no contiene los metadatos dinámicos HDR10+. Al eliminar el origen se pierden para siempre."
        }
        Msg::Hdr10PlusDroppedHint => "Los metadatos dinámicos HDR10+ no se trasladan a la salida.",
        Msg::InverseTelecineHint => {
            "Las películas con telecine (DVD NTSC) recuperan sus fotogramas originales en lugar de desentrelazarse. Requiere Desentrelazar."
        }
        Msg::CfgDaemonAuthToken => "Token de acceso del daemon",
        Msg::CfgDaemonAllowInsecureLan => "Permitir bind LAN inseguro (HTTP sin cifrar)",
        Msg::CfgDaemonBehindProxy => "Detrás de un proxy inverso",
        Msg::DaemonLegacyConsent => {
            "El daemon estaba deshabilitado. Al iniciarlo podrían reanudarse las conversiones guardadas. Ejecuta `av1converter --start` una vez para continuar."
        }
        Msg::DaemonManualLan => {
            "El inicio automático requiere una dirección de bucle local. Ejecuta `av1converter --start` para escuchar en la red."
        }
        Msg::DaemonListening => "Daemon escuchando en",
        Msg::DaemonPublicHttp => {
            "Aviso: este daemon expuesto a la red usa HTTP sin cifrar. Colócalo detrás de HTTPS o úsalo solo en una red de confianza."
        }
        Msg::DaemonPublicHttpRefused => {
            "Se rechaza un bind fuera de loopback sobre HTTP sin cifrar. Pon daemon.allow_insecure_lan = true para aceptarlo, o usa 127.0.0.1 con un proxy HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "No había un token de acceso seguro, así que se ha generado uno y guardado en la configuración. El daemon lo lee desde ahí."
        }
        Msg::EncoderUnavailable => {
            "Aviso: el codificador seleccionado no está en esta compilación de FFmpeg; todas las conversiones fallarán."
        }
        Msg::ConfigUnreadableRefused => {
            "No se pudo leer config.toml; corríjalo o elimínelo y vuelva a intentarlo"
        }
        Msg::DaemonShuttingDown => "Apagando, deteniendo la codificación actual...",
        Msg::DaemonStarted => "Daemon iniciado en segundo plano",
        Msg::DaemonStartFailed => "El daemon no pudo iniciarse; consulta el registro en",
        Msg::DaemonAlreadyRunning => "El daemon ya está en ejecución",
        Msg::DaemonRefusedTuiEncoding => {
            "Una TUI (pid {pid}) está codificando. Termínala o ciérrala antes de iniciar el daemon."
        }
        Msg::DaemonRunning => "El daemon está en ejecución",
        Msg::DaemonNotRunning => "El daemon no está en ejecución",
        Msg::DaemonStopped => "Daemon detenido",
        Msg::DaemonStopFailed => "No se pudo detener el daemon:",
        Msg::DaemonStopHint => "Deténlo con: av1converter --stop",
        Msg::DaemonServiceInstalled => "El daemon se iniciará al iniciar sesión",
        Msg::DaemonServiceStillStarting => {
            "El daemon todavía se está iniciando; ejecuta av1converter --status en un momento para comprobarlo."
        }
        Msg::DaemonServiceUninstalled => "El daemon ya no se iniciará al iniciar sesión",
        Msg::DaemonServiceFailed => "No se pudo actualizar el inicio automático:",
        Msg::DaemonServiceUnsupported => {
            "El arranque al iniciar sesión solo está disponible en Linux (systemd) y macOS"
        }
        Msg::DaemonServiceLingerHint => {
            "En una máquina sin sesión gráfica: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Se inicia al iniciar sesión",
        Msg::DaemonAutostartOff => "No se inicia al iniciar sesión",
        Msg::ClearFinished => "Quitar completados",
        Msg::SelectFolderRecursive => "Seleccionar una carpeta (recursiva)",
        Msg::TracksLocked => {
            "Este trabajo ya se está codificando — las pistas no se pueden cambiar."
        }
        Msg::ApplyRemaining => "Aplicar a los archivos restantes",
        Msg::TracksApplied => "Aplicado a {n} archivos",
        Msg::SelectAll => "Seleccionar todo",
        Msg::ClearAll => "Deseleccionar todo",
        Msg::RemovedFinished => "Se quitaron {n} trabajos completados",
        Msg::NothingAdded => "No se añadió nada",
        Msg::RemoveFromQueue => "Quitar de la cola",
        Msg::GroupGeneral => "General",
        Msg::GroupQuality => "Calidad",
        Msg::GroupPerformance => "Rendimiento",
        Msg::GroupAudio => "Audio",
        Msg::GroupDaemon => "Daemon",
        Msg::GroupVideo => "Imagen",
        Msg::PictureCropped => "recortado a {width}×{height}",
        Msg::PictureDeinterlaced => "desentrelazado",
        Msg::PictureInverseTelecined => "telecine inverso aplicado",
        Msg::GroupRateFactors => "Factores de calidad",
        Msg::CfgOutputDirectory => "Carpeta de salida",
        Msg::CfgSelectAllFallback => "Seleccionar todas las pistas como alternativa",
        Msg::CfgAudioModeOpus => "Convertir a Opus",
        Msg::RestartRequired => "Requiere reiniciar el daemon.",
        Msg::DeleteSourceWarning => {
            "Permanente: tras superar la calidad de video, se elimina el origen. Audio, subtítulos y metadatos no se verifican."
        }
        Msg::BackToQueue => "Volver a la cola",
        Msg::ConfirmTracks => "Confirmar pistas",
        Msg::ErrOutsideBrowseRoot => "Esa ruta está fuera de la carpeta de navegación configurada.",
        Msg::ErrPathMissing => "Esa ruta no existe.",
        Msg::ErrNotVideoFile => "Ese archivo no es un archivo de vídeo.",
        Msg::ErrNotDirectory => "Esa ruta no es una carpeta.",
        Msg::ErrReadDirectory => "No se puede leer la carpeta: {error}",
        Msg::ErrJobEncoding => "Ese archivo ya se está codificando.",
        Msg::ErrJobNotEditable => "Ese archivo se está codificando o ya ha terminado.",
        Msg::ErrTargetChanged => {
            "El códec de salida ha cambiado en los ajustes. Revisa este archivo de nuevo antes de codificarlo."
        }
        Msg::ErrJobRipping => "Ese archivo se está extrayendo del disco.",
        Msg::ErrExperimentalSource => {
            "H.266 no admite títulos de disco, remux ni este tipo de Dolby Vision. Elige un codificador AV1 en los ajustes para este archivo."
        }
        Msg::ErrExperimentalDisc => {
            "Los títulos de disco solo se pueden codificar en AV1. Termínalos o quítalos antes de elegir un códec experimental, o elige un codificador AV1 para extraerlos."
        }
        Msg::ErrCodecChecking => {
            "Aún se está comprobando si FFmpeg puede escribir {codec} en {container}. Inténtalo de nuevo en un momento."
        }
        Msg::ErrCodecUnavailable => {
            "El FFmpeg del daemon no puede escribir un archivo {codec} válido en {container}. Instala una versión que pueda y reinicia el daemon, o elige otro formato."
        }
        Msg::EncoderSvtAv2 => "AV2 (experimental)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · Solo SDR. Reproducción limitada. Se conserva el original. Requiere una compilación compatible de FFmpeg con parches."
        }
        Msg::Av2Notice => {
            "AV2 (experimental) · MP4 · Solo SDR. Reproducción limitada. Se conserva el original."
        }
        Msg::ErrAv2Source => "AV2 requiere un archivo SDR sin remux ni extracción de disco.",
        Msg::ErrAv2Movie => "Falló la validación del MP4 AV2. Se conserva el original.",
        Msg::EncoderVvenc => "H.266 / VVC (experimental)",
        Msg::CfgVvcPreset => "Preajuste VVC",
        Msg::CfgVvcQp => "QP de VVC",
        Msg::DescVvenc => {
            "Mucho más lento que AV1 y solo a veces más pequeño. Nunca elimina el original."
        }
        Msg::DescVvcPreset => {
            "0 es el más rápido; 4 es el más lento y el que mejor comprime. Predeterminado: 2."
        }
        Msg::DescVvcQp => {
            "Calidad fija de 0 a 63. Un valor menor da más calidad y un archivo más grande. Predeterminado: 24."
        }
        Msg::ProbeChecking => "El daemon está comprobando qué puede escribir su FFmpeg.",
        Msg::ProbeMissingEncoder => "El FFmpeg del daemon no incluye este codificador.",
        Msg::ProbeDecodeFailed => {
            "El FFmpeg del daemon no puede decodificar este formato, así que no se podría comprobar el resultado."
        }
        Msg::ProbeFailed => "Una codificación de prueba en este contenedor falló en el daemon.",
        Msg::VvcNotice => {
            "Codificación experimental H.266 / VVC: lenta y compatible con pocos reproductores. El original siempre se conserva."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 no puede mantener Dolby Vision. La salida usa la imagen estándar incluida en este archivo."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 no puede mantener Dolby Vision. Este archivo de perfil 5 se convierte a HDR10 en la GPU y no se verifica con VMAF."
        }
        Msg::ErrScanRunning => "Ya hay otro análisis recursivo de carpetas en curso.",
        Msg::ErrScanDiscFirst => "Analiza el disco antes de extraer sus títulos.",
        Msg::ErrAutostartLocalOnly => {
            "El inicio automático solo puede cambiarse desde el equipo que ejecuta el daemon."
        }
        Msg::ErrIo => "Error de E/S durante '{operation}' en '{path}': {message}",
        Msg::ErrAnalysisFailed => "El análisis del vídeo ha fallado: {message}",
        Msg::ErrConfigFailed => "Error de configuración: {message}",
        Msg::ErrVmafFailed => "El cálculo de VMAF ha fallado: {message}",
        Msg::ErrParseFailed => "Error de análisis en {context}: {message}",
        Msg::ErrCommandFailed => "La ejecución del comando ha fallado: {message}",
        Msg::ErrAnalysisPanicked => "El análisis ha fallado en {path}",
        Msg::ErrNoVideoStream => "El archivo no tiene ningún flujo de vídeo",
        Msg::ErrMissingDecoder => {
            "Este FFmpeg no puede decodificar {codec}. Instala una versión completa de FFmpeg y vuelve a añadir el archivo"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "El origen ha cambiado desde el análisis; quítalo y vuelve a añadirlo"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "El origen ha cambiado mientras se preparaba la tarea; quítalo y vuelve a añadirlo"
        }
        Msg::ErrSourceHoldFailed => {
            "No se ha podido mantener abierto el archivo de origen: {error}"
        }
        Msg::ErrOutputIsInput => {
            "La ruta de salida coincide con el archivo de entrada; comprueba el sufijo y el contenedor"
        }
        Msg::ErrOutputExists => "El archivo de salida ya existe y no se sobrescribirá",
        Msg::ErrOutputAppeared => {
            "El archivo de salida ha aparecido durante la codificación y no se sobrescribirá"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg se ha detenido {missing}s antes de los {duration}s del origen y aun así ha indicado éxito"
        }
        Msg::ErrFfmpegFailed => "FFmpeg ha fallado ({status})",
        Msg::ErrPathNotUtf8 => "La ruta del archivo no es UTF-8 válido: {path}",
        Msg::ErrEncodePanicked => "La codificación ha fallado en {path}",
        Msg::Browse => "Examinar…",
        Msg::RemoveRipPrompt => "¿Quitar este trabajo? Se eliminará el archivo extraído del disco.",
        Msg::ClearFinishedRipPrompt => {
            "¿Quitar los trabajos terminados? Se eliminarán los archivos extraídos del disco entre ellos."
        }
        Msg::TerminalTooSmall => {
            "Terminal demasiado pequeño. Ajústalo al menos a {w} × {h}. Pulsa q para salir."
        }
        Msg::DaemonVersionMismatch => {
            "El daemon en ejecución es la versión {daemon}, esta TUI es la {tui}. Ejecuta `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "El daemon está en ejecución pero no responde en {addr}.",
        Msg::DaemonUnreachableRetrying => "Daemon inaccesible, reintentando…",
        Msg::DaemonTokenRejected => {
            "El daemon rechazó el token de acceso de esta TUI. Revisa `daemon.auth_token` en config.toml."
        }
        Msg::JobRemovedByDaemon => "Este trabajo ya no está en la cola del daemon.",
        Msg::TracksNotConfirmed => {
            "Los cambios de pistas aún no se han aplicado. Vuelve a abrir el archivo y pulsa Enter para aplicarlos."
        }
        Msg::NoAudioSelected => "Sin audio seleccionado: la salida no tendrá sonido.",
        Msg::DaemonRestartedEditDiscarded => {
            "El daemon se reinició; se descartó la selección de pistas."
        }
        Msg::DaemonRequestFailed => "El daemon no respondió: {error}",
        Msg::HostSettingsReadOnly => {
            "Los ajustes del host son de solo lectura: el daemon ve esta TUI como un cliente remoto."
        }
        Msg::DepsTitle => "Dependencias",
        Msg::DepFfmpeg => "FFmpeg y FFprobe (8.0+)",
        Msg::DepHevc => "Decodificador HEVC (H.265)",
        Msg::DepH264 => "Decodificador H.264",
        Msg::DepVc1 => "Decodificador VC-1",
        Msg::DepSvtAv1 => "Codificador SVT-AV1",
        Msg::DepVmaf => "Verificación VMAF",
        Msg::DepOpus => "Transcodificación de audio Opus",
        Msg::DepLibplacebo => "libplacebo (mapeo de tono DV perfil 5)",
        Msg::DepMakemkv => "MakeMKV (extracción de discos)",
        Msg::DepInstalled => "Instalado",
        Msg::DepMissing => "Ausente",
        Msg::DepCopyCommand => "Copiar comando",
        Msg::DepCopied => "Comando copiado al portapapeles",
        Msg::DepNoCommand => {
            "No hay instalación de una línea en esta plataforma — consulta la documentación"
        }
        Msg::Retry => "Reintentar",
        Msg::RetryAll => "Reintentar todos",
        Msg::RetryRefused => "Archivos que no se pudieron reintentar: {n}",
        Msg::ErrJobNotEncoding => "Este archivo no se está codificando.",
        Msg::SkipFile => "Omitir archivo actual",
        Msg::SkipFilePrompt => "¿Detener la codificación de {file}? Los demás archivos continúan.",
        Msg::CopyPath => "Copiar ruta de salida",
        Msg::PathCopied => "Ruta de salida copiada",
        Msg::FinishedWithErrors => "Finalizado con errores",
        Msg::ApplyRemainingPrompt => {
            "¿Usar estas opciones para este archivo y {n} más, y ponerlos en cola? Las pistas se asocian por posición."
        }
        Msg::ApplyRemainingDiffers => "Archivos con pistas distintas: {m}. Revísalos antes.",
        Msg::ValueNone => "Ninguno",
        Msg::DescRateFactorAuto => {
            "Punto desde el que el CRF automático busca el valor más alto que alcanza el umbral VMAF."
        }
        Msg::ValueNotSet => "Sin definir",
        Msg::ValueUnrestricted => "Sin límite",
        Msg::ValueSystemTemp => "Carpeta temporal del sistema",
        Msg::ValueAllTracks => "Todas las pistas",
        Msg::DescLanguage => "Idioma de la interfaz y de los mensajes del daemon.",
        Msg::DescEncoder => {
            "SVT-AV1 usa la CPU. Los demás necesitan una GPU NVIDIA, Intel o AMD compatible."
        }
        Msg::DescBorders => "Estilo de las esquinas de paneles y diálogos.",
        Msg::DescSvtPreset => {
            "0 es el más lento y el que mejor comprime; 13 es el más rápido. Predeterminado: 4."
        }
        Msg::DescNvencPreset => {
            "p1 es el más rápido; p7 es el más lento y ofrece la mejor calidad. Predeterminado: p4."
        }
        Msg::DescQualityPreset => {
            "Más calidad produce archivos más grandes. Con Personalizado ajustas tú cada resolución."
        }
        Msg::DescVmafEnabled => {
            "Compara cada salida con su origen tras codificar. Necesario para el CRF automático y para eliminar orígenes."
        }
        Msg::DescVmafThreshold => {
            "Puntuación mínima, de 0 a 100, tanto para la media como para el peor fotograma muestreado. Predeterminado: 90."
        }
        Msg::DescRateFactor => "Los valores más bajos dan mejor calidad y archivos más grandes.",
        Msg::DescFilmGrain => "Intensidad del grano de película recreado, de 0 (desactivado) a 50.",
        Msg::DescOutputSuffix => "Se añade al final de los nombres de los archivos de salida.",
        Msg::DescOutputContainer => "Formato de los nuevos archivos de salida.",
        Msg::DescSameDirectory => {
            "Guarda cada salida junto a su origen. Si está desactivado, usa la carpeta de salida."
        }
        Msg::DescOutputDirectory => {
            "Carpeta existente para las salidas que no se guardan junto al origen. Las extracciones de disco siempre la usan."
        }
        Msg::DescTrackLanguages => {
            "Códigos de idioma separados por comas, por ejemplo eng, ita. Se seleccionan las pistas que coinciden."
        }
        Msg::DescSelectAllFallback => {
            "Si no coincide ninguna pista, las selecciona todas. Si está desactivado, conserva la primera pista de audio y ningún subtítulo."
        }
        Msg::DescAudioMode => {
            "El ajuste inicial de los archivos nuevos. Puedes cambiarlo en cada pista."
        }
        Msg::DescOpusBitrate => {
            "El estéreo usa el doble de este valor y el 5.1 seis veces. Predeterminado: 64."
        }
        Msg::DescSkipOpus => "Copia las pistas Opus en lugar de volver a codificarlas.",
        Msg::DescCrop => "Detecta las bandas negras y las elimina.",
        Msg::DescDeinterlace => {
            "Detecta el vídeo entrelazado, común en los DVD, y lo convierte en fotogramas completos."
        }
        Msg::DescDiscRipsOnly => "Los archivos que añades tú no se recortan ni se desentrelazan.",
        Msg::DescBindAddress => {
            "Dirección en la que escucha el daemon. 127.0.0.1 solo permite este equipo."
        }
        Msg::DescPort => "Puerto en el que escucha el daemon. Predeterminado: 8399.",
        Msg::DescBrowseRoot => {
            "Solo se pueden explorar o convertir los archivos de esta carpeta. Obligatoria para el acceso por red."
        }
        Msg::DescAccessToken => {
            "Contraseña con la que los clientes se conectan al daemon. Se crea automáticamente. Déjala en blanco para conservar la actual."
        }
        Msg::InsecureLanWarning => {
            "Si está activado con una dirección de escucha de red, otros dispositivos pueden acceder al daemon y el token de acceso viaja sin cifrar."
        }
        Msg::DescBehindProxy => {
            "Actívalo si un proxy inverso en este equipo reenvía al daemon. Todos los clientes cuentan entonces como remotos, así que los ajustes de Daemon y Disco pasan a ser de solo lectura también aquí. Para desactivarlo, detén el daemon y edita config.toml."
        }
        Msg::DescMakemkvconPath => {
            "Ubicación de makemkvcon. Déjalo en blanco para encontrarlo automáticamente."
        }
        Msg::DescStagingDirectory => "Donde los títulos extraídos esperan a ser codificados.",
        Msg::EditValue => "Escribir valor",
        Msg::InvalidNumber => "Introduce un número entre {min} y {max}",
        Msg::InvalidWholeNumber => "Introduce un número entero entre {min} y {max}",
        Msg::NextSection => "Sección siguiente",
        Msg::PreviousSection => "Sección anterior",
        Msg::ShowHidden => "Mostrar ocultos",
        Msg::HideHidden => "Ocultar ocultos",
        Msg::Search => "Buscar",
        Msg::RemoveFromList => "Quitar de la lista",
        Msg::WorkContinues => {
            "El trabajo continúa en segundo plano. Ejecuta av1converter para verlo o av1converter --stop para detenerlo."
        }
        Msg::FinishingRequests => {
            "Esperando a que el daemon acepte los últimos cambios. Pulsa Ctrl+C para no esperar."
        }
        Msg::ExitAppAllPrompt => {
            "Se perderán los ajustes sin guardar y los archivos o pistas sin confirmar. ¿Salir de todos modos?"
        }
        Msg::Help => "Ayuda",
        Msg::HelpShiftNote => "Las mayúsculas requieren Mayús.",
        Msg::FirstLast => "Primero / último",
        Msg::TenRows => "Mover 10 filas",
    }
}
