use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Naviga",
        Msg::MoveUp => "Sposta su",
        Msg::Select => "Seleziona",
        Msg::Proceed => "Procedi",
        Msg::Back => "Indietro",
        Msg::Toggle => "Attiva/disattiva",
        Msg::Quit => "Esci",
        Msg::Continue => "Continua",
        Msg::Cancel => "Annulla",
        Msg::Confirm => "Conferma",
        Msg::NewConversion => "Nuova conversione",
        Msg::Adjust => "Regola",
        Msg::EditText => "Modifica testo",
        Msg::Save => "Salva",
        Msg::SwitchPanel => "Cambia pannello",
        Msg::SwitchMode => "Cambia modalità",
        Msg::AllAudio => "Tutto l'audio",
        Msg::AllSubs => "Tutti i sottotitoli",
        Msg::CopyTracks => "Copia",
        Msg::ToOpus => "In Opus",
        Msg::AllOpus => "Tutto in Opus",
        Msg::AddToQueue => "Aggiungi alla coda",
        Msg::AlreadyOpus => "già Opus",
        Msg::SubtitleNotIncluded => "non incluso: il contenitore non lo supporta",
        Msg::OpusUnavailable => "libopus assente",
        Msg::AudioMode | Msg::AudioTracks => "Tracce audio",
        Msg::OpusBitratePerChannel => "Opus kbps per canale",
        Msg::SkipAlreadyOpus => "Salta tracce già in Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Apri cartella",
        Msg::SelectThisFolder => "Seleziona questa cartella",
        Msg::SelectCurrentFolder => "Seleziona la cartella corrente",
        Msg::SwitchFile => "Cambia file",
        Msg::Cancelling => "Annullamento…",
        Msg::MenuTitle => "Menu",
        Msg::AppTitle => "Convertitore video AV1",
        Msg::Connected => "Connesso",
        Msg::Disconnected => "Disconnesso",
        Msg::QueueEmpty => "Coda vuota",
        Msg::SelectedFile => "File selezionato",
        Msg::Session => "Sessione",
        Msg::DiscActivity => "Operazione sul disco in corso",
        Msg::VerificationFailed => "Verifica non riuscita",
        Msg::HomeOpenFile => "Apri file video",
        Msg::HomeOpenFolderRecursive => "Apri cartella (ricorsivo)",
        Msg::HomeRipDisc => "Estrai da DVD / Blu-ray",
        Msg::DiscSelectDrive => "Seleziona unità",
        Msg::DiscSelectTitles => "Seleziona titoli",
        Msg::DiscNothingSelected => "Contrassegna un titolo con Spazio prima di estrarre.",
        Msg::DiscOpenFolder => "Apri una cartella disco…",
        Msg::DiscSelectFolder => "Seleziona cartella disco",
        Msg::DiscScanThisFolder => "Analizza questo disco",
        Msg::DiscScanThisImage => "Analizza immagine disco",
        Msg::DiscScanning => "Scansione del disco…",
        Msg::DiscDiscovering => "Ricerca delle unità ottiche…",
        Msg::DiscNoTitles => "Nessun titolo trovato su questo disco",
        Msg::DiscRipAction => "Estrai",
        Msg::DiscChapterCount => "{n} capitoli",
        Msg::StatusRipping => "Estrazione",
        Msg::DiscNotInstalled => {
            "MakeMKV non trovato. Installalo da makemkv.com oppure imposta makemkvcon_path in [disc] nel file config.toml."
        }
        Msg::DiscNoDrive => "Nessuna unità ottica trovata",
        Msg::DiscDriveEmpty => "L'unità è vuota. Inserisci un disco e riprova.",
        Msg::DiscPermissionDenied => {
            "Impossibile aprire l'unità: permesso negato. Su Linux aggiungi il tuo utente al gruppo 'cdrom'."
        }
        Msg::DiscKeyExpired => {
            "La chiave Blu-ray di MakeMKV è scaduta. Aggiornala in MakeMKV: non è un difetto di questo programma. I DVD non sono interessati."
        }
        Msg::DiscUnreadable => {
            "Impossibile leggere il disco. Potrebbe essere danneggiato, non supportato o essere stato espulso."
        }
        Msg::DiscInsufficientSpace => {
            "Spazio insufficiente nella cartella di staging per questo titolo"
        }
        Msg::DiscChanged => "Il disco nell'unità non è quello analizzato. Ripeti la scansione.",
        Msg::DiscNoDestination => {
            "Imposta una cartella di output nelle impostazioni prima di estrarre: la codifica non può essere scritta nella cartella di staging."
        }
        Msg::DiscNotADiscFolder => {
            "Questo non è un disco copiato: scegli una cartella che contenga VIDEO_TS o BDMV, oppure un'immagine ISO."
        }
        Msg::DiscFailedPrefix => "MakeMKV ha segnalato",
        Msg::Configuration => "Configurazione",
        Msg::EncoderLabel => "Encoder",
        Msg::VmafDisabled => "Validazione qualità VMAF disattivata",
        Msg::VmafEnabledOpen => "Validazione qualità VMAF attiva (soglia: ",
        Msg::DepsNotAvailable => "Dipendenze richieste non disponibili",
        Msg::CurrentDirectory => "Cartella corrente",
        Msg::SelectVideoFile => "Seleziona file video",
        Msg::SelectFolder => "Seleziona cartella",
        Msg::SelectedCount => "{n} selezionati",
        Msg::NoVideoFiles => "Nessun file video trovato in questa cartella",
        Msg::ScanningFiles => "Scansione dei file…",
        Msg::ConfirmSelection => "Conferma selezione",
        Msg::Files | Msg::FileLabel => "File",
        Msg::FilesSelectedCount => "{n} file selezionati",
        Msg::ResolutionLabel => "Risoluzione",
        Msg::TypeLabel => "Tipo",
        Msg::ModeLabel => "Modalità",
        Msg::OutputFileLabel => "File di output",
        Msg::RemuxOnly => "Solo remux (copia video)",
        Msg::EncodeVideo => "Codifica video (AV1)",
        Msg::VideoInfo => "Info video",
        Msg::ScrollDetails => "Scorri dettagli",
        Msg::DiscOperationRunning => "Un'operazione su disco è già in corso",
        Msg::DetectingEncoder => "Rilevamento del codificatore AV1…",
        Msg::SubtitleTracks => "Tracce sottotitoli",
        Msg::SpaceToToggle => "Spazio per attivare",
        Msg::ForcedTag => "Forzato",
        Msg::Unknown => "Sconosciuto",
        Msg::DvDialogTitle => "Sorgente Dolby Vision",
        Msg::DvDialogPrompt => "Questo file contiene Dolby Vision. Come deve essere convertito?",
        Msg::DvOptionKeep => "AV1 con Dolby Vision (profilo 10)",
        Msg::DvOptionKeepDesc => "Mantiene i metadati dinamici nel flusso AV1",
        Msg::DvOptionHdr10 => "AV1 con vero HDR10",
        Msg::DvOptionHdr10Desc => "Rimuove il livello DV, mantiene i metadati statici HDR10",
        Msg::DvP5Warning => {
            "Il profilo 5 non ha un livello base HDR10: mantenere DV richiede un lettore compatibile DV; HDR10 usa tone mapping su GPU (Vulkan)."
        }
        Msg::DvRecommended => "consigliato",
        Msg::DvRequiresSvt => "Il passthrough Dolby Vision richiede l'encoder SVT-AV1",
        Msg::DvModeHelp => "Modo DV",
        Msg::DvKeptTag => "mantenuto",
        Msg::DvConvertedTag => "in HDR10",
        Msg::UseRecommended => "Usa l'opzione consigliata",
        Msg::AnalyzingFilesTitle => "Analisi file...",
        Msg::Encoding => "Codifica",
        Msg::ConversionQueue => "Coda di conversione",
        Msg::Waiting => "In attesa...",
        Msg::Complete => "Completato!",
        Msg::StatusAnalyzing => "Analisi...",
        Msg::StatusConfiguring => "In attesa delle tracce",
        Msg::StatusReady => "Pronto",
        Msg::StatusVerifying => "Verifica qualità...",
        Msg::StatusSearching => "Ricerca del CRF...",
        Msg::StatusDone => "Fatto",
        Msg::Elapsed => "Trascorso",
        Msg::Eta => "Stima",
        Msg::Cancelled => "Annullato",
        Msg::Error => "Errore",
        Msg::ConversionComplete => "Conversione completata!",
        Msg::Success => "Successo",
        Msg::QualityWarning => "Avviso qualità",
        Msg::SourceLabel => "Sorgente",
        Msg::OutputLabel | Msg::GroupOutput => "Output",
        Msg::ReductionLabel => "Riduzione",
        Msg::SizeIncrease => "Aumento dimensioni",
        Msg::SourceFileDeleted => "File sorgente eliminato",
        Msg::SourceKept => "Sorgente mantenuta",
        Msg::KeepDvConverted => "Dolby Vision è stato convertito in HDR10",
        Msg::KeepAudioTranscoded => "l'audio è stato ricodificato e VMAF non lo verifica",
        Msg::KeepSubtitleChanged => {
            "una traccia di sottotitoli selezionata è stata convertita o esclusa"
        }
        Msg::KeepDvProfile7 => {
            "il livello di miglioramento Dolby Vision profilo 7 non viene trasferito"
        }
        Msg::KeepChromaOrBitDepth => {
            "croma o profondità di bit possono essere ridotti dalla codifica 4:2:0 a 10 bit"
        }
        Msg::KeepStreamsUnchecked => "i flussi della sorgente non sono stati verificati",
        Msg::KeepExtraStreams => "la sorgente ha flussi video o dati che l'uscita non contiene",
        Msg::KeepAttachments => "copertine o allegati non vengono trasferiti nell'uscita",
        Msg::KeepCancelled => "è stato richiesto l'annullamento",
        Msg::KeepOutputChanged => "l'uscita codificata è cambiata prima dell'eliminazione",
        Msg::KeepFlushFailed => "l'uscita codificata non è stata scritta su disco",
        Msg::KeepSymlink => "la sorgente è un collegamento simbolico",
        Msg::KeepSourceChanged => "la sorgente è cambiata durante il lavoro",
        Msg::KeepDeleteFailed => "l'eliminazione della sorgente non è riuscita",
        Msg::KeepLedgerUnwritable => {
            "non è stato possibile scrivere il registro delle eliminazioni"
        }
        Msg::KeepPictureProcessed => "l'uscita è stata ritagliata o deinterlacciata",
        Msg::KeepHdr10PlusDropped => {
            "i suoi metadati dinamici HDR10+ non vengono riportati nell'uscita"
        }
        Msg::TimeLabel => "Tempo",
        Msg::ResultTitle => "Risultato",
        Msg::Summary => "Riepilogo",
        Msg::Results => "Risultati",
        Msg::Converted => "Convertiti",
        Msg::Skipped => "Saltati",
        Msg::Errors => "Errori",
        Msg::TotalSpaceSaved => "Spazio totale risparmiato",
        Msg::TotalSpaceIncreased => "Aumento totale delle dimensioni",
        Msg::TotalTime => "Tempo totale",
        Msg::ThresholdLabel => "soglia",
        Msg::SourceDeletedTag => "sorgente eliminata",
        Msg::SourceKeptTag => "sorgente mantenuta",
        Msg::QualExcellent => "Eccellente",
        Msg::QualVeryGood => "Molto buono",
        Msg::QualGood => "Buono",
        Msg::QualFair => "Discreto",
        Msg::QualPoor => "Scarso",
        Msg::QualBad => "Pessimo",
        Msg::CancelEncodingTitle => "Annulla codifica",
        Msg::CancelEncodingPrompt => {
            "Annullare la codifica in corso? Anche i file in attesa di codifica verranno annullati."
        }
        Msg::CancelDiscTitle => "Annulla operazione disco",
        Msg::CancelDiscPrompt => "Annullare la scansione o l'estrazione del disco in corso?",
        Msg::ExitAppTitle => "Esci dall'applicazione",
        Msg::ExitAppPrompt => "I file o le tracce non confermati andranno persi. Uscire comunque?",
        Msg::ExitAppUnsavedPrompt => "Le impostazioni non salvate andranno perse. Uscire comunque?",
        Msg::DiscardConfigTitle => "Annulla modifiche",
        Msg::DiscardConfigPrompt => {
            "Ci sono modifiche non salvate. Vuoi scartarle e tornare al menu principale?"
        }
        Msg::CancelAnalysisTitle => "Annulla analisi",
        Msg::CancelAnalysisPrompt => "Annullare l'analisi dei file rimanenti?",
        Msg::FinishResetPrompt => "Svuotare la coda e tornare alla schermata iniziale?",
        Msg::Yes => "Sì",
        Msg::No => "No",
        Msg::Settings => "Impostazioni",
        Msg::SavedExclaim => "Salvato!",
        Msg::UnsavedChanges => "Modifiche non salvate",
        Msg::InvalidAddress => "Inserisci un indirizzo IP valido",
        Msg::InvalidPort => "Inserisci una porta da 1 a 65535",
        Msg::InvalidContainer => "Il contenitore deve essere mkv, mp4 o webm",
        Msg::InvalidAuthToken => {
            "Il token di accesso deve usare caratteri ASCII stampabili, senza spazi"
        }
        Msg::OutputDirectoryMissing => {
            "Salvato, ma la cartella di output non esiste: le codifiche e le estrazioni dei dischi che scrivono lì falliranno finché non viene creata o cambiata"
        }
        Msg::OutputDirectoryInvalid => "La cartella di output deve essere una cartella esistente",
        Msg::BrowseRootRequired => {
            "Serve una cartella base daemon (daemon.browse_root) per un bind fuori dal loopback"
        }
        Msg::QueueUnreadable => {
            "Impossibile leggere la coda salvata; il contenuto è stato conservato in {path}"
        }
        Msg::BrowseRootInvalid => "La cartella base daemon deve essere una cartella esistente",
        Msg::StagingDirectoryInvalid => {
            "La cartella di staging dischi deve essere una cartella esistente"
        }
        Msg::MakemkvconInvalid => {
            "Il percorso di MakeMKV deve essere un file esistente chiamato makemkvcon o makemkvcon64"
        }
        Msg::TokenTooShort => "Il token di accesso deve contenere almeno 32 caratteri",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "La cartella di output deve essere una cartella esistente dentro la cartella base daemon"
        }
        Msg::SettingsRestoreFailed => {
            "Le impostazioni sono state rifiutate, ma config.toml le contiene ancora: non è stato possibile riscrivere quelle precedenti"
        }
        Msg::BrowseRootExcludesJobs => "La nuova cartella base esclude uno o più lavori in coda",
        Msg::QueuedRipsNeedOutputDirectory => {
            "Le estrazioni dei dischi in coda richiedono una cartella di output"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "Le estrazioni dei dischi in coda si trovano nella cartella di staging attuale"
        }
        Msg::ThresholdTooLowToDelete => {
            "Una soglia VMAF di 0 non dimostra nulla: alzala o disattiva l'eliminazione dell'originale"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Tracce",
        Msg::CfgGroupDisc => "Disco",
        Msg::CfgVmafThreshold => "Soglia VMAF",
        Msg::CfgVmafEnabled => "VMAF attivo",
        Msg::CfgDeleteSource => "Elimina sorgente se VMAF OK",
        Msg::CfgCrfMode => "Scelta del CRF",
        Msg::CrfModeFixed => "Fisso",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automatico",
        Msg::CrfModeHint => {
            "Automatico codifica brevi campioni con diversi valori di CRF e sceglie il più alto che raggiunge la soglia VMAF. Una codifica completa che la manca viene rifatta una volta con un CRF più basso."
        }
        Msg::CfgSvtPreset => "Preset SVT-AV1",
        Msg::CfgNvencPreset => "Preset NVENC",
        Msg::CfgQualityPreset => "Preset qualità",
        Msg::QpLow => "Bassa",
        Msg::QpMedium => "Media",
        Msg::QpHigh => "Alta",
        Msg::QpCustom => "Personalizzato",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Grana pellicola",
        Msg::CfgQsvQuality => "Qualità QSV",
        Msg::CfgAmfQuality => "Qualità AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (software)",
        Msg::VmafMinScore => "(min {score})",
        Msg::CfgOutputSuffix => "Suffisso output",
        Msg::CfgOutputContainer => "Contenitore output",
        Msg::CfgSameDirectory => "Output nella stessa cartella",
        Msg::CfgAudioLanguages => "Lingue audio preferite",
        Msg::CfgSubtitleLanguages => "Lingue sottotitoli preferite",
        Msg::CfgLanguage => "Lingua",
        Msg::GroupAppearance => "Aspetto",
        Msg::CfgTheme => "Tema",
        Msg::ThemePreview => "Anteprima del tema",
        Msg::ThemeHint => {
            "←/→ mostra l’anteprima. Il tema viene salvato per il tuo account, non per il demone."
        }
        Msg::CfgIcons => "Icone",
        Msg::CfgBorders => "Bordi",
        Msg::CfgMotion => "Anima le attività",
        Msg::BordersRounded => "Arrotondati",
        Msg::BordersPlain => "Semplici",
        Msg::IconsHint => {
            "Nerd Font richiede un font modificato in questo terminale. ASCII semplifica anche bordi e punteggiatura."
        }
        Msg::MotionHint => "Anima il lavoro senza percentuale, come analisi e verifica.",
        Msg::AppearanceLoadFailed => {
            "Impossibile caricare appearance.toml. Uso l’aspetto predefinito."
        }
        Msg::AppearanceSaveFailed => {
            "Impossibile salvare appearance.toml. Nessuna impostazione inviata al demone: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Aspetto salvato in locale. Impostazioni del demone non confermate: {error}"
        }
        Msg::SettingsSavePending => "Salvataggio in corso. Riprova dopo la risposta del demone.",
        Msg::CfgDaemonAutostart => "Avvia all'accesso",
        Msg::CfgDaemonAutostartHint => {
            "Avvia il daemon all’accesso per riprendere i lavori in coda senza aprire la TUI. Si applica subito, senza salvare."
        }
        Msg::CfgDaemonBindAddress => "Indirizzo di ascolto daemon",
        Msg::CfgDaemonPort => "Porta daemon",
        Msg::CfgDaemonBrowseRoot => "Cartella base daemon",
        Msg::CfgMakemkvconPath => "Eseguibile MakeMKV",
        Msg::CfgStagingDirectory => "Cartella di staging dischi",
        Msg::CfgCrop => "Ritaglia le bande nere",
        Msg::CfgDeinterlace => "Deinterlaccia",
        Msg::CfgInverseTelecine => "Telecine inverso",
        Msg::CfgDiscRipsOnly => "Ritaglia/deinterlaccia solo i dischi",
        Msg::CfgDeleteProcessedSource => "Elimina sorgenti ritagliate/deinterlacciate",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF confronta con la sorgente ritagliata o deinterlacciata allo stesso modo: non può dimostrare che il ritaglio o il deinterlacciamento fossero corretti."
        }
        Msg::CfgDeleteHdr10PlusSource => "Elimina sorgenti HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "L'uscita AV1 non contiene i metadati dinamici HDR10+. Eliminando la sorgente vanno persi per sempre."
        }
        Msg::Hdr10PlusDroppedHint => {
            "I metadati dinamici HDR10+ non vengono riportati nell'uscita."
        }
        Msg::InverseTelecineHint => {
            "I film in telecine (DVD NTSC) tornano ai fotogrammi originali invece di essere deinterlacciati. Richiede Deinterlaccia."
        }
        Msg::CfgDaemonAuthToken => "Token di accesso daemon",
        Msg::CfgDaemonAllowInsecureLan => "Consenti bind LAN non sicuro (HTTP in chiaro)",
        Msg::CfgDaemonBehindProxy => "Dietro un reverse proxy",
        Msg::DaemonLegacyConsent => {
            "Il daemon era disabilitato. Avviandolo potresti riprendere le conversioni salvate. Esegui `av1converter --start` una volta per continuare."
        }
        Msg::DaemonManualLan => {
            "L'avvio automatico richiede un indirizzo di loopback. Esegui `av1converter --start` per ascoltare sulla rete."
        }
        Msg::DaemonListening => "Daemon in ascolto su",
        Msg::DaemonPublicHttp => {
            "Attenzione: questo daemon esposto in rete usa HTTP non cifrato. Proteggilo con HTTPS o usalo solo su una rete fidata."
        }
        Msg::DaemonPublicHttpRefused => {
            "Rifiuto di un bind non-loopback su HTTP in chiaro. Imposta daemon.allow_insecure_lan = true per accettare, oppure usa 127.0.0.1 con un reverse proxy HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "Non era impostato un token di accesso sicuro: ne è stato generato uno e salvato nella configurazione. Il daemon lo legge da lì."
        }
        Msg::EncoderUnavailable => {
            "Attenzione: l'encoder selezionato non è presente in questa build di FFmpeg; ogni conversione fallirà."
        }
        Msg::ConfigUnreadableRefused => {
            "Impossibile leggere config.toml; correggilo o rimuovilo e riprova"
        }
        Msg::DaemonShuttingDown => "Arresto in corso, interruzione della codifica corrente...",
        Msg::DaemonStarted => "Daemon avviato in background",
        Msg::DaemonStartFailed => "Avvio del daemon non riuscito; vedi il log in",
        Msg::DaemonAlreadyRunning => "Il daemon è già in esecuzione",
        Msg::DaemonRefusedTuiEncoding => {
            "Una TUI (pid {pid}) sta codificando. Termina o chiudila prima di avviare il daemon."
        }
        Msg::DaemonRunning => "Il daemon è in esecuzione",
        Msg::DaemonNotRunning => "Il daemon non è in esecuzione",
        Msg::DaemonStopped => "Daemon arrestato",
        Msg::DaemonStopFailed => "Impossibile arrestare il daemon:",
        Msg::DaemonStopHint => "Arrestalo con: av1converter --stop",
        Msg::DaemonServiceInstalled => "Il daemon si avvierà all'accesso",
        Msg::DaemonServiceStillStarting => {
            "Il daemon si sta ancora avviando; esegui av1converter --status tra poco per controllarlo."
        }
        Msg::DaemonServiceUninstalled => "Il daemon non si avvierà più all'accesso",
        Msg::DaemonServiceFailed => "Impossibile aggiornare l'avvio automatico:",
        Msg::DaemonServiceUnsupported => {
            "L'avvio all'accesso è supportato solo su Linux (systemd) e macOS"
        }
        Msg::DaemonServiceLingerHint => {
            "Su una macchina senza sessione grafica: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Si avvia all'accesso",
        Msg::DaemonAutostartOff => "Non si avvia all'accesso",
        Msg::ClearFinished => "Rimuovi completati",
        Msg::SelectFolderRecursive => "Seleziona una cartella (ricorsiva)",
        Msg::TracksLocked => "Questo lavoro è già in codifica — le tracce non sono modificabili.",
        Msg::ApplyRemaining => "Applica ai file rimanenti",
        Msg::TracksApplied => "Applicato a {n} file",
        Msg::SelectAll => "Seleziona tutto",
        Msg::ClearAll => "Deseleziona tutto",
        Msg::RemovedFinished => "Rimossi {n} lavori completati",
        Msg::NothingAdded => "Nessun file aggiunto",
        Msg::RemoveFromQueue => "Rimuovi dalla coda",
        Msg::GroupGeneral => "Generale",
        Msg::GroupQuality => "Qualità",
        Msg::GroupPerformance => "Prestazioni",
        Msg::GroupAudio => "Audio",
        Msg::GroupDaemon => "Daemon",
        Msg::GroupVideo => "Immagine",
        Msg::PictureCropped => "ritagliato a {width}×{height}",
        Msg::PictureDeinterlaced => "deinterlacciato",
        Msg::PictureInverseTelecined => "telecine inverso applicato",
        Msg::GroupRateFactors => "Fattori di qualità",
        Msg::CfgOutputDirectory => "Cartella di output",
        Msg::CfgSelectAllFallback => "Seleziona tutte le tracce come ripiego",
        Msg::CfgAudioModeOpus => "Converti in Opus",
        Msg::RestartRequired => "Richiede il riavvio del daemon.",
        Msg::DeleteSourceWarning => {
            "Permanente: superato il controllo qualità video, la sorgente viene eliminata. Audio, sottotitoli e metadati non vengono verificati."
        }
        Msg::BackToQueue => "Torna alla coda",
        Msg::ConfirmTracks => "Conferma tracce",
        Msg::ErrOutsideBrowseRoot => {
            "Quel percorso è fuori dalla cartella di navigazione configurata."
        }
        Msg::ErrPathMissing => "Quel percorso non esiste.",
        Msg::ErrNotVideoFile => "Quel file non è un file video.",
        Msg::ErrNotDirectory => "Quel percorso non è una cartella.",
        Msg::ErrReadDirectory => "Impossibile leggere la cartella: {error}",
        Msg::ErrJobEncoding => "Quel file è già in codifica.",
        Msg::ErrJobNotEditable => "Quel file è in codifica o già terminato.",
        Msg::ErrTargetChanged => {
            "Il codec di uscita nelle impostazioni è cambiato. Ricontrolla questo file prima della codifica."
        }
        Msg::ErrJobRipping => "Quel file è in estrazione dal disco.",
        Msg::ErrExperimentalSource => {
            "H.266 non accetta titoli estratti da un disco, remux o questo tipo di Dolby Vision. Per questo file scegli un encoder AV1 nelle impostazioni."
        }
        Msg::ErrExperimentalDisc => {
            "I titoli dei dischi possono essere codificati solo in AV1. Completali o rimuovili prima di scegliere un codec sperimentale, oppure scegli un encoder AV1 per estrarli."
        }
        Msg::ErrCodecChecking => {
            "È ancora in corso la verifica che FFmpeg possa scrivere {codec} in {container}. Riprova tra un momento."
        }
        Msg::ErrCodecUnavailable => {
            "L'FFmpeg del daemon non può scrivere un file {codec} funzionante in {container}. Installa una versione compatibile e riavvia il daemon, oppure scegli un altro formato."
        }
        Msg::EncoderSvtAv2 => "AV2 (sperimentale)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · Solo SDR. Riproduzione limitata. Originale conservato. Richiede una versione compatibile di FFmpeg con patch."
        }
        Msg::Av2Notice => {
            "AV2 (sperimentale) · MP4 · Solo SDR. Riproduzione limitata. Originale conservato."
        }
        Msg::ErrAv2Source => "AV2 richiede un file SDR senza remux o estrazione da disco.",
        Msg::ErrAv2Movie => "Verifica MP4 AV2 non riuscita. Originale conservato.",
        Msg::EncoderVvenc => "H.266 / VVC (sperimentale)",
        Msg::CfgVvcPreset => "Preset VVC",
        Msg::CfgVvcQp => "QP VVC",
        Msg::DescVvenc => {
            "Molto più lento di AV1 e solo a volte più piccolo. Non elimina mai l'originale."
        }
        Msg::DescVvcPreset => {
            "0 è il più veloce; 4 è il più lento e comprime meglio. Predefinito: 2."
        }
        Msg::DescVvcQp => {
            "Qualità fissa da 0 a 63. Un valore più basso dà più qualità e un file più grande. Predefinito: 24."
        }
        Msg::ProbeChecking => "Il daemon sta verificando che cosa può scrivere il suo FFmpeg.",
        Msg::ProbeMissingEncoder => "L'FFmpeg del daemon non include questo encoder.",
        Msg::ProbeDecodeFailed => {
            "L'FFmpeg del daemon non può decodificare questo formato, quindi il risultato non sarebbe verificabile."
        }
        Msg::ProbeFailed => {
            "Una codifica di prova in questo contenitore non è riuscita sul daemon."
        }
        Msg::VvcNotice => {
            "Codifica sperimentale H.266 / VVC: lenta e supportata da pochi lettori. L'originale viene sempre conservato."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 non può mantenere Dolby Vision. L'uscita usa l'immagine standard contenuta in questo file."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 non può mantenere Dolby Vision. Questo file con profilo 5 viene convertito in HDR10 sulla GPU e non viene verificato con VMAF."
        }
        Msg::ErrScanRunning => "È già in corso un'altra scansione ricorsiva di cartelle.",
        Msg::ErrScanDiscFirst => "Scansiona il disco prima di estrarne i titoli.",
        Msg::ErrAutostartLocalOnly => {
            "L'avvio automatico può essere modificato solo dal computer che esegue il daemon."
        }
        Msg::ErrIo => "Errore di I/O durante '{operation}' su '{path}': {message}",
        Msg::ErrAnalysisFailed => "Analisi del video non riuscita: {message}",
        Msg::ErrConfigFailed => "Errore di configurazione: {message}",
        Msg::ErrVmafFailed => "Calcolo VMAF non riuscito: {message}",
        Msg::ErrParseFailed => "Errore di analisi in {context}: {message}",
        Msg::ErrCommandFailed => "Esecuzione del comando non riuscita: {message}",
        Msg::ErrAnalysisPanicked => "L'analisi si è interrotta su {path}",
        Msg::ErrNoVideoStream => "Il file non contiene alcun flusso video",
        Msg::ErrMissingDecoder => {
            "Questo FFmpeg non può decodificare {codec}. Installa una versione completa di FFmpeg, poi aggiungi di nuovo il file"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "La sorgente è cambiata dopo l'analisi; rimuovila e aggiungila di nuovo"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "La sorgente è cambiata durante la preparazione del lavoro; rimuovila e aggiungila di nuovo"
        }
        Msg::ErrSourceHoldFailed => "Impossibile mantenere aperto il file sorgente: {error}",
        Msg::ErrOutputIsInput => {
            "Il percorso di uscita coincide con il file di ingresso; controlla suffisso e contenitore"
        }
        Msg::ErrOutputExists => "Il file di uscita esiste già e non verrà sovrascritto",
        Msg::ErrOutputAppeared => {
            "Il file di uscita è comparso durante la codifica e non verrà sovrascritto"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg si è fermato {missing}s prima dei {duration}s della sorgente segnalando comunque successo"
        }
        Msg::ErrFfmpegFailed => "FFmpeg non riuscito ({status})",
        Msg::ErrPathNotUtf8 => "Il percorso del file non è UTF-8 valido: {path}",
        Msg::ErrEncodePanicked => "La codifica si è interrotta su {path}",
        Msg::Browse => "Sfoglia…",
        Msg::RemoveRipPrompt => {
            "Rimuovere questo lavoro? Il file estratto dal disco verrà eliminato."
        }
        Msg::ClearFinishedRipPrompt => {
            "Rimuovere i lavori completati? I file estratti dal disco tra questi verranno eliminati."
        }
        Msg::TerminalTooSmall => {
            "Terminale troppo piccolo. Ridimensionalo ad almeno {w} × {h}. Premi q per uscire."
        }
        Msg::DaemonVersionMismatch => {
            "Il daemon in esecuzione è la versione {daemon}, questa TUI è la {tui}. Esegui `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "Il daemon è in esecuzione ma non risponde su {addr}.",
        Msg::DaemonUnreachableRetrying => "Daemon non raggiungibile, nuovo tentativo…",
        Msg::DaemonTokenRejected => {
            "Il daemon ha rifiutato il token di accesso di questa TUI. Controlla `daemon.auth_token` in config.toml."
        }
        Msg::JobRemovedByDaemon => "Questo lavoro non è più nella coda del daemon.",
        Msg::TracksNotConfirmed => {
            "Modifiche alle tracce non ancora applicate. Riapri il file e premi Invio per applicarle."
        }
        Msg::NoAudioSelected => "Nessun audio selezionato: il file di output sarà muto.",
        Msg::DaemonRestartedEditDiscarded => {
            "Il daemon è stato riavviato; la selezione delle tracce è stata scartata."
        }
        Msg::DaemonRequestFailed => "Il daemon non ha risposto: {error}",
        Msg::HostSettingsReadOnly => {
            "Le impostazioni dell'host sono di sola lettura: il daemon vede questa TUI come un client remoto."
        }
        Msg::DepsTitle => "Dipendenze",
        Msg::DepFfmpeg => "FFmpeg e FFprobe (8.0+)",
        Msg::DepHevc => "Decodificatore HEVC (H.265)",
        Msg::DepH264 => "Decodificatore H.264",
        Msg::DepVc1 => "Decodificatore VC-1",
        Msg::DepSvtAv1 => "Codificatore SVT-AV1",
        Msg::DepVmaf => "Verifica VMAF",
        Msg::DepOpus => "Transcodifica audio Opus",
        Msg::DepLibplacebo => "libplacebo (tone-mapping DV profilo 5)",
        Msg::DepMakemkv => "MakeMKV (rippaggio dischi)",
        Msg::DepInstalled => "Installato",
        Msg::DepMissing => "Mancante",
        Msg::DepCopyCommand => "Copia comando",
        Msg::DepCopied => "Comando copiato negli appunti",
        Msg::DepNoCommand => {
            "Nessuna installazione a riga singola su questa piattaforma — vedi la documentazione"
        }
        Msg::Retry => "Riprova",
        Msg::RetryAll => "Riprova tutti",
        Msg::RetryRefused => "File che non è stato possibile riprovare: {n}",
        Msg::ErrJobNotEncoding => "Questo file non è in codifica.",
        Msg::SkipFile => "Salta file corrente",
        Msg::SkipFilePrompt => "Interrompere la codifica di {file}? Gli altri file continuano.",
        Msg::CopyPath => "Copia percorso output",
        Msg::PathCopied => "Percorso output copiato",
        Msg::FinishedWithErrors => "Completato con errori",
        Msg::ApplyRemainingPrompt => {
            "Usare queste scelte per questo file e altri {n} e metterli in coda? Le tracce sono abbinate per posizione."
        }
        Msg::ApplyRemainingDiffers => "File con tracce diverse: {m}. Controllali prima.",
        Msg::ValueNone => "Nessuno",
        Msg::DescRateFactorAuto => {
            "Punto da cui il CRF automatico cerca il valore più alto che raggiunge la soglia VMAF."
        }
        Msg::ValueNotSet => "Non impostata",
        Msg::ValueUnrestricted => "Nessun limite",
        Msg::ValueSystemTemp => "Cartella temporanea di sistema",
        Msg::ValueAllTracks => "Tutte le tracce",
        Msg::DescLanguage => "Lingua dell’interfaccia e dei messaggi del daemon.",
        Msg::DescEncoder => {
            "SVT-AV1 usa la CPU. Gli altri richiedono una GPU NVIDIA, Intel o AMD supportata."
        }
        Msg::DescBorders => "Stile degli angoli di pannelli e finestre.",
        Msg::DescSvtPreset => {
            "0 è il più lento e comprime meglio; 13 è il più veloce. Predefinito: 4."
        }
        Msg::DescNvencPreset => {
            "p1 è il più veloce; p7 è il più lento e offre la qualità migliore. Predefinito: p4."
        }
        Msg::DescQualityPreset => {
            "Una qualità più alta produce file più grandi. Con Personalizzato imposti tu ogni risoluzione."
        }
        Msg::DescVmafEnabled => {
            "Confronta ogni output con la sorgente dopo la codifica. Serve per il CRF automatico e per eliminare le sorgenti."
        }
        Msg::DescVmafThreshold => {
            "Punteggio minimo, da 0 a 100, sia per la media sia per il peggior fotogramma campionato. Predefinito: 90."
        }
        Msg::DescRateFactor => "Valori più bassi danno qualità migliore e file più grandi.",
        Msg::DescFilmGrain => "Intensità della grana pellicola ricreata, da 0 (disattivata) a 50.",
        Msg::DescOutputSuffix => "Aggiunto alla fine dei nomi dei file di output.",
        Msg::DescOutputContainer => "Formato dei nuovi file di output.",
        Msg::DescSameDirectory => {
            "Salva ogni output accanto alla sorgente. Se disattivato, usa la cartella di output."
        }
        Msg::DescOutputDirectory => {
            "Cartella esistente per gli output non salvati accanto alla sorgente. Le estrazioni da disco la usano sempre."
        }
        Msg::DescTrackLanguages => {
            "Codici lingua separati da virgole, ad esempio eng, ita. Le tracce corrispondenti vengono selezionate."
        }
        Msg::DescSelectAllFallback => {
            "Se nessuna traccia corrisponde, le seleziona tutte. Se disattivato, tiene la prima traccia audio e nessun sottotitolo."
        }
        Msg::DescAudioMode => {
            "L’impostazione iniziale dei nuovi file. Puoi cambiarla per ogni traccia."
        }
        Msg::DescOpusBitrate => {
            "Lo stereo usa il doppio di questo valore e il 5.1 sei volte. Predefinito: 64."
        }
        Msg::DescSkipOpus => "Copia le tracce Opus invece di ricodificarle.",
        Msg::DescCrop => "Rileva le bande nere e le rimuove.",
        Msg::DescDeinterlace => {
            "Rileva il video interlacciato, comune nei DVD, e lo converte in fotogrammi interi."
        }
        Msg::DescDiscRipsOnly => {
            "I file che aggiungi tu non vengono ritagliati né deinterlacciati."
        }
        Msg::DescBindAddress => {
            "Indirizzo su cui ascolta il daemon. 127.0.0.1 consente solo questo computer."
        }
        Msg::DescPort => "Porta su cui ascolta il daemon. Predefinita: 8399.",
        Msg::DescBrowseRoot => {
            "Solo i file in questa cartella possono essere sfogliati o convertiti. Obbligatoria per l’accesso dalla rete."
        }
        Msg::DescAccessToken => {
            "Password con cui i client si collegano al daemon. Creata automaticamente. Lascia vuoto per mantenere quella attuale."
        }
        Msg::InsecureLanWarning => {
            "Se attivo con un indirizzo di ascolto di rete, altri dispositivi possono raggiungere il daemon e il token di accesso viaggia in chiaro."
        }
        Msg::DescBehindProxy => {
            "Attiva se un reverse proxy su questo computer inoltra al daemon. Ogni client conta allora come remoto, quindi le impostazioni Daemon e Disco diventano di sola lettura anche qui. Per disattivarlo, ferma il daemon e modifica config.toml."
        }
        Msg::DescMakemkvconPath => {
            "Posizione di makemkvcon. Lascia vuoto per trovarlo automaticamente."
        }
        Msg::DescStagingDirectory => "Dove i titoli estratti attendono la codifica.",
        Msg::EditValue => "Digita valore",
        Msg::InvalidNumber => "Inserisci un numero da {min} a {max}",
        Msg::InvalidWholeNumber => "Inserisci un numero intero da {min} a {max}",
        Msg::NextSection => "Sezione successiva",
        Msg::PreviousSection => "Sezione precedente",
        Msg::ShowHidden => "Mostra nascosti",
        Msg::HideHidden => "Nascondi nascosti",
        Msg::Search => "Cerca",
        Msg::RemoveFromList => "Togli dall’elenco",
        Msg::WorkContinues => {
            "Il lavoro continua in background. Esegui av1converter per vederlo o av1converter --stop per fermarlo."
        }
        Msg::FinishingRequests => {
            "In attesa che il daemon accetti le ultime modifiche. Premi Ctrl+C per non attendere."
        }
        Msg::ExitAppAllPrompt => {
            "Le impostazioni non salvate e i file o le tracce non confermati andranno persi. Uscire comunque?"
        }
        Msg::Help => "Aiuto",
        Msg::HelpShiftNote => "Le maiuscole richiedono Maiusc.",
        Msg::FirstLast => "Primo / ultimo",
        Msg::TenRows => "Sposta di 10 righe",
    }
}
