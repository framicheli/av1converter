use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Naviguer",
        Msg::MoveUp => "Monter",
        Msg::Select => "Sélectionner",
        Msg::Proceed | Msg::Continue => "Continuer",
        Msg::Back => "Retour",
        Msg::Toggle => "Basculer",
        Msg::Quit => "Quitter",
        Msg::Cancel => "Annuler",
        Msg::Confirm => "Confirmer",
        Msg::NewConversion => "Nouvelle conversion",
        Msg::Adjust => "Ajuster",
        Msg::EditText => "Modifier le texte",
        Msg::Save => "Enregistrer",
        Msg::SwitchPanel => "Changer de panneau",
        Msg::SwitchMode => "Changer de mode",
        Msg::AllAudio => "Tout l'audio",
        Msg::AllSubs => "Tous les sous-titres",
        Msg::CopyTracks => "Copier",
        Msg::ToOpus => "En Opus",
        Msg::AllOpus => "Tout en Opus",
        Msg::AddToQueue => "Ajouter à la file",
        Msg::AlreadyOpus => "déjà Opus",
        Msg::SubtitleNotIncluded => "non inclus : le conteneur ne le prend pas en charge",
        Msg::OpusUnavailable => "libopus absent",
        Msg::AudioMode | Msg::AudioTracks => "Pistes audio",
        Msg::OpusBitratePerChannel => "Opus kbps par canal",
        Msg::SkipAlreadyOpus => "Ignorer les pistes déjà en Opus",
        Msg::OpenFolderAction => "Ouvrir le dossier",
        Msg::SelectThisFolder => "Sélectionner ce dossier",
        Msg::SelectCurrentFolder => "Sélectionner le dossier actuel",
        Msg::SwitchFile => "Changer de fichier",
        Msg::Cancelling => "Annulation…",
        Msg::MenuTitle => "Menu",
        Msg::AppTitle => "Convertisseur vidéo AV1",
        Msg::Connected => "Connecté",
        Msg::Disconnected => "Déconnecté",
        Msg::QueueEmpty => "File d’attente vide",
        Msg::SelectedFile => "Fichier sélectionné",
        Msg::Session => "Session",
        Msg::DiscActivity => "Opération sur le disque en cours",
        Msg::VerificationFailed => "Échec de la vérification",
        Msg::HomeOpenFile => "Ouvrir un fichier vidéo",
        Msg::HomeOpenFolder => "Ouvrir un dossier",
        Msg::HomeOpenFolderRecursive => "Ouvrir un dossier (récursif)",
        Msg::HomeRipDisc => "Extraire un DVD / Blu-ray",
        Msg::DiscSelectDrive => "Choisir le lecteur",
        Msg::DiscSelectTitles => "Choisir les titres",
        Msg::DiscNothingSelected => "Marquez un titre avec Espace avant d'extraire.",
        Msg::DiscOpenFolder => "Ouvrir un dossier de disque…",
        Msg::DiscSelectFolder => "Choisir le dossier du disque",
        Msg::DiscScanThisFolder => "Analyser ce disque",
        Msg::DiscScanThisImage => "Analyser l'image disque",
        Msg::DiscScanning => "Analyse du disque…",
        Msg::DiscDiscovering => "Recherche des lecteurs optiques…",
        Msg::DiscNoTitles => "Aucun titre trouvé sur ce disque",
        Msg::DiscRipAction => "Extraire",
        Msg::DiscChapterCount => "{n} chapitres",
        Msg::StatusRipping => "Extraction",
        Msg::DiscNotInstalled => {
            "MakeMKV est introuvable. Installez-le depuis makemkv.com ou renseignez makemkvcon_path dans [disc] du fichier config.toml."
        }
        Msg::DiscNoDrive => "Aucun lecteur optique trouvé",
        Msg::DiscDriveEmpty => "Le lecteur est vide. Insérez un disque et réessayez.",
        Msg::DiscPermissionDenied => {
            "Impossible d'ouvrir le lecteur : permission refusée. Sous Linux, ajoutez votre utilisateur au groupe « cdrom »."
        }
        Msg::DiscKeyExpired => {
            "La clé Blu-ray de MakeMKV a expiré. Renouvelez-la dans MakeMKV ; ce n'est pas un défaut de cet outil. Les DVD ne sont pas concernés."
        }
        Msg::DiscUnreadable => {
            "Le disque n'a pas pu être lu. Il est peut-être endommagé, non pris en charge ou a été éjecté."
        }
        Msg::DiscInsufficientSpace => "Espace insuffisant dans le dossier temporaire pour ce titre",
        Msg::DiscChanged => {
            "Le disque dans le lecteur n'est pas celui qui a été analysé. Relancez l'analyse."
        }
        Msg::DiscNoDestination => {
            "Choisissez un dossier de sortie dans les paramètres avant d'extraire : l'encodage ne peut pas être écrit dans le dossier temporaire."
        }
        Msg::DiscNotADiscFolder => {
            "Ce n'est pas un disque copié : choisissez un dossier contenant VIDEO_TS ou BDMV, ou une image ISO."
        }
        Msg::DiscFailedPrefix => "MakeMKV a signalé",
        Msg::Configuration => "Configuration",
        Msg::EncoderLabel => "Encodeur",
        Msg::VmafDisabled => "Validation de qualité VMAF désactivée",
        Msg::VmafEnabledOpen => "Validation de qualité VMAF activée (seuil : ",
        Msg::DepsNotAvailable => "Dépendances requises non disponibles",
        Msg::CurrentDirectory => "Dossier actuel",
        Msg::SelectVideoFile => "Sélectionner un fichier vidéo",
        Msg::SelectFolder => "Sélectionner un dossier",
        Msg::SelectedCount => "{n} sélectionnés",
        Msg::NoVideoFiles => "Aucun fichier vidéo trouvé dans ce dossier",
        Msg::ScanningFiles => "Analyse des fichiers…",
        Msg::ConfirmSelection => "Confirmer la sélection",
        Msg::Files => "Fichiers",
        Msg::FilesSelectedCount => "{n} fichiers sélectionnés",
        Msg::FileLabel => "Fichier",
        Msg::ResolutionLabel => "Résolution",
        Msg::TypeLabel => "Type",
        Msg::ModeLabel => "Mode",
        Msg::OutputFileLabel => "Fichier de sortie",
        Msg::RemuxOnly => "Remux seul (copier la vidéo)",
        Msg::EncodeVideo => "Encoder la vidéo (AV1)",
        Msg::VideoInfo => "Infos vidéo",
        Msg::ScrollDetails => "Faire défiler les détails",
        Msg::DiscOperationRunning => "Une opération sur disque est déjà en cours",
        Msg::DetectingEncoder => "Détection de l'encodeur AV1…",
        Msg::SubtitleTracks => "Pistes de sous-titres",
        Msg::SpaceToToggle => "Espace pour basculer",
        Msg::ForcedTag => "Forcé",
        Msg::Unknown => "Inconnu",
        Msg::DvDialogTitle => "Source Dolby Vision",
        Msg::DvDialogPrompt => "Ce fichier contient du Dolby Vision. Comment le convertir ?",
        Msg::DvOptionKeep => "AV1 avec Dolby Vision (profil 10)",
        Msg::DvOptionKeepDesc => "Conserve les métadonnées dynamiques dans le flux AV1",
        Msg::DvOptionHdr10 => "AV1 avec HDR10 véritable",
        Msg::DvOptionHdr10Desc => "Supprime la couche DV, conserve les métadonnées statiques HDR10",
        Msg::DvP5Warning => {
            "Le profil 5 n'a pas de couche de base HDR10 : garder le DV exige un lecteur compatible DV ; HDR10 applique un tone mapping GPU (Vulkan)."
        }
        Msg::DvRecommended => "recommandé",
        Msg::DvRequiresSvt => "Le passthrough Dolby Vision nécessite l'encodeur SVT-AV1",
        Msg::DvModeHelp => "Mode DV",
        Msg::DvKeptTag => "conservé",
        Msg::DvConvertedTag => "vers HDR10",
        Msg::UseRecommended => "Utiliser la recommandation",
        Msg::AnalyzingFilesTitle => "Analyse des fichiers...",
        Msg::Encoding => "Encodage",
        Msg::ConversionQueue => "File de conversion",
        Msg::Waiting => "En attente...",
        Msg::Complete => "Terminé !",
        Msg::StatusAnalyzing => "Analyse...",
        Msg::StatusConfiguring => "En attente des pistes",
        Msg::StatusReady => "Prêt",
        Msg::StatusVerifying => "Vérification de la qualité...",
        Msg::StatusSearching => "Recherche du CRF...",
        Msg::StatusDone => "Terminé",
        Msg::Elapsed => "Écoulé",
        Msg::Eta => "ETA",
        Msg::Cancelled => "Annulé",
        Msg::Error => "Erreur",
        Msg::ConversionComplete => "Conversion terminée !",
        Msg::Success => "Réussi",
        Msg::QualityWarning => "Avertissement de qualité",
        Msg::SourceLabel => "Source",
        Msg::OutputLabel | Msg::GroupOutput => "Sortie",
        Msg::ReductionLabel => "Réduction",
        Msg::SizeIncrease => "Augmentation de taille",
        Msg::SourceFileDeleted => "Fichier source supprimé",
        Msg::SourceKept => "Source conservée",
        Msg::KeepDvConverted => "Dolby Vision a été converti en HDR10",
        Msg::KeepAudioTranscoded => "l'audio a été réencodé et VMAF ne le vérifie pas",
        Msg::KeepSubtitleChanged => {
            "une piste de sous-titres sélectionnée a été convertie ou omise"
        }
        Msg::KeepDvProfile7 => "la couche d'amélioration Dolby Vision profil 7 n'est pas conservée",
        Msg::KeepChromaOrBitDepth => {
            "la chroma ou la profondeur de bits peut être réduite par l'encodage 4:2:0 10 bits"
        }
        Msg::KeepStreamsUnchecked => "les flux de la source n'ont pas pu être vérifiés",
        Msg::KeepExtraStreams => "la source a des flux vidéo ou de données absents de la sortie",
        Msg::KeepAttachments => {
            "les pochettes ou pièces jointes ne sont pas conservées dans la sortie"
        }
        Msg::KeepCancelled => "l'annulation a été demandée",
        Msg::KeepOutputChanged => "la sortie encodée a changé avant la suppression",
        Msg::KeepFlushFailed => "la sortie encodée n'a pas pu être écrite sur le disque",
        Msg::KeepSymlink => "la source est un lien symbolique",
        Msg::KeepSourceChanged => "la source a changé pendant le travail",
        Msg::KeepDeleteFailed => "la suppression de la source a échoué",
        Msg::KeepLedgerUnwritable => "le journal des suppressions n'a pas pu être écrit",
        Msg::KeepPictureProcessed => "la sortie a été recadrée ou désentrelacée",
        Msg::KeepHdr10PlusDropped => {
            "ses métadonnées dynamiques HDR10+ ne sont pas reprises dans la sortie"
        }
        Msg::TimeLabel => "Temps",
        Msg::ResultTitle => "Résultat",
        Msg::Summary => "Résumé",
        Msg::Results => "Résultats",
        Msg::Converted => "Convertis",
        Msg::Skipped => "Ignorés",
        Msg::Errors => "Erreurs",
        Msg::TotalSpaceSaved => "Espace total économisé",
        Msg::TotalSpaceIncreased => "Augmentation totale de taille",
        Msg::TotalTime => "Temps total",
        Msg::ThresholdLabel => "seuil",
        Msg::SourceDeletedTag => "source supprimée",
        Msg::SourceKeptTag => "source conservée",
        Msg::QualExcellent => "Excellent",
        Msg::QualVeryGood => "Très bon",
        Msg::QualGood => "Bon",
        Msg::QualFair => "Correct",
        Msg::QualPoor => "Médiocre",
        Msg::QualBad => "Mauvais",
        Msg::CancelEncodingTitle => "Annuler l'encodage",
        Msg::CancelEncodingPrompt => {
            "Annuler l'encodage en cours ? Les tâches en attente d'encodage sont aussi annulées."
        }
        Msg::CancelDiscTitle => "Annuler l'opération disque",
        Msg::CancelDiscPrompt => "Annuler l'analyse ou l'extraction du disque en cours ?",
        Msg::ExitAppTitle => "Quitter l'application",
        Msg::ExitAppPrompt => {
            "Les fichiers ou pistes non confirmés seront perdus. Quitter quand même ?"
        }
        Msg::ExitAppUnsavedPrompt => {
            "Les paramètres non enregistrés seront perdus. Quitter quand même ?"
        }
        Msg::DiscardConfigTitle => "Annuler les modifications",
        Msg::DiscardConfigPrompt => {
            "Des modifications ne sont pas enregistrées. Les annuler et revenir à l'accueil ?"
        }
        Msg::CancelAnalysisTitle => "Annuler l'analyse",
        Msg::CancelAnalysisPrompt => "Annuler l'analyse des fichiers restants ?",
        Msg::FinishResetPrompt => "Vider la file et revenir à l'écran d'accueil ?",
        Msg::Yes => "Oui",
        Msg::No => "Non",
        Msg::Settings => "Paramètres",
        Msg::SavedExclaim => "Enregistré !",
        Msg::UnsavedChanges => "Modifications non enregistrées",
        Msg::InvalidAddress => "Saisissez une adresse IP valide",
        Msg::InvalidPort => "Saisissez un port compris entre 1 et 65535",
        Msg::InvalidContainer => "Le conteneur doit être mkv, mp4 ou webm",
        Msg::InvalidAuthToken => {
            "Le jeton d'accès doit utiliser des caractères ASCII imprimables, sans espaces"
        }
        Msg::OutputDirectoryMissing => {
            "Enregistré, mais le dossier de sortie n'existe pas : les encodages et les extractions de disques qui y écrivent échoueront tant qu'il n'est pas créé ou modifié"
        }
        Msg::OutputDirectoryInvalid => "Le dossier de sortie doit être un dossier existant",
        Msg::BrowseRootRequired => {
            "Un dossier racine du daemon (daemon.browse_root) est requis pour écouter hors loopback"
        }
        Msg::QueueUnreadable => {
            "Impossible de lire la file enregistrée ; son contenu a été conservé dans {path}"
        }
        Msg::BrowseRootInvalid => "Le dossier racine du daemon doit être un dossier existant",
        Msg::StagingDirectoryInvalid => {
            "Le dossier temporaire des disques doit être un dossier existant"
        }
        Msg::MakemkvconInvalid => {
            "Le chemin de MakeMKV doit être un fichier existant nommé makemkvcon ou makemkvcon64"
        }
        Msg::TokenTooShort => "Le jeton d'accès doit contenir au moins 32 caractères",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "Le dossier de sortie doit être un dossier existant dans le dossier racine du daemon"
        }
        Msg::SettingsRestoreFailed => {
            "Les paramètres ont été refusés, mais config.toml les contient encore : les paramètres précédents n'ont pas pu être réécrits"
        }
        Msg::BrowseRootExcludesJobs => {
            "Le nouveau dossier racine exclut une ou plusieurs tâches de la file"
        }
        Msg::QueuedRipsNeedOutputDirectory => {
            "Les extractions de disques en file ont besoin d'un dossier de sortie"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "Les extractions de disques en file sont dans le dossier de préparation actuel"
        }
        Msg::ThresholdTooLowToDelete => {
            "Un seuil VMAF de 0 ne prouve rien : augmentez-le ou désactivez la suppression de la source"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Pistes",
        Msg::CfgGroupDisc => "Disque",
        Msg::CfgVmafThreshold => "Seuil VMAF",
        Msg::CfgVmafEnabled => "VMAF activé",
        Msg::CfgDeleteSource => "Supprimer la source si VMAF OK",
        Msg::CfgCrfMode => "Choix du CRF",
        Msg::CrfModeFixed => "Fixe",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automatique",
        Msg::CrfModeHint => {
            "Automatique encode de courts extraits à plusieurs valeurs de CRF et retient la plus haute qui atteint le seuil VMAF. Un encodage complet qui le manque est refait une fois avec un CRF plus bas."
        }
        Msg::CfgSvtPreset => "Préréglage SVT-AV1",
        Msg::CfgNvencPreset => "Préréglage NVENC",
        Msg::CfgQualityPreset => "Préréglage de qualité",
        Msg::QpLow => "Basse",
        Msg::QpMedium => "Moyenne",
        Msg::QpHigh => "Haute",
        Msg::QpCustom => "Personnalisé",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Grain de film",
        Msg::CfgQsvQuality => "Qualité QSV",
        Msg::CfgAmfQuality => "Qualité AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (logiciel)",
        Msg::VmafMinScore => "(min {score})",
        Msg::CfgOutputSuffix => "Suffixe de sortie",
        Msg::CfgOutputContainer => "Conteneur de sortie",
        Msg::CfgSameDirectory => "Sortie dans le même dossier",
        Msg::CfgAudioLanguages => "Langues audio préférées",
        Msg::CfgSubtitleLanguages => "Langues de sous-titres préférées",
        Msg::CfgLanguage => "Langue",
        Msg::GroupAppearance => "Apparence",
        Msg::CfgTheme => "Thème",
        Msg::ThemePreview => "Aperçu du thème",
        Msg::ThemeHint => {
            "←/→ affiche un aperçu. Le thème est enregistré pour votre compte, pas pour le démon."
        }
        Msg::CfgIcons => "Icônes",
        Msg::CfgBorders => "Bordures",
        Msg::CfgMotion => "Animer l’activité",
        Msg::BordersRounded => "Arrondies",
        Msg::BordersPlain => "Simples",
        Msg::IconsHint => {
            "Nerd Font nécessite une police modifiée dans ce terminal. ASCII simplifie aussi les bordures et la ponctuation."
        }
        Msg::MotionHint => "Anime les tâches sans pourcentage, comme l’analyse et la vérification.",
        Msg::AppearanceLoadFailed => {
            "Impossible de charger appearance.toml. L’apparence par défaut est utilisée."
        }
        Msg::AppearanceSaveFailed => {
            "Échec de l’enregistrement de appearance.toml. Aucun réglage envoyé au démon : {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Apparence enregistrée localement. Réglages du démon non confirmés : {error}"
        }
        Msg::SettingsSavePending => "Enregistrement en cours. Réessayez après la réponse du démon.",
        Msg::CfgDaemonAutostart => "Démarrer à la connexion",
        Msg::CfgDaemonAutostartHint => {
            "Démarrer le daemon à la connexion pour reprendre les tâches en attente sans ouvrir la TUI. S’applique immédiatement, sans enregistrer."
        }
        Msg::CfgDaemonBindAddress => "Adresse d'écoute du daemon",
        Msg::CfgDaemonPort => "Port du daemon",
        Msg::CfgDaemonBrowseRoot => "Dossier racine du daemon",
        Msg::CfgMakemkvconPath => "Exécutable MakeMKV",
        Msg::CfgStagingDirectory => "Dossier temporaire des disques",
        Msg::CfgCrop => "Recadrer les bandes noires",
        Msg::CfgDeinterlace => "Désentrelacer",
        Msg::CfgInverseTelecine => "Télécinéma inverse",
        Msg::CfgDiscRipsOnly => "Recadrer/désentrelacer les disques seulement",
        Msg::CfgDeleteProcessedSource => "Supprimer les sources recadrées/désentrelacées",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF compare à la source recadrée ou désentrelacée de la même façon : il ne peut pas montrer que le recadrage ou le désentrelacement étaient justes."
        }
        Msg::CfgDeleteHdr10PlusSource => "Supprimer les sources HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "La sortie AV1 ne contient pas les métadonnées dynamiques HDR10+. Supprimer la source les perd définitivement."
        }
        Msg::Hdr10PlusDroppedHint => {
            "Les métadonnées dynamiques HDR10+ ne sont pas reprises dans la sortie."
        }
        Msg::InverseTelecineHint => {
            "Les films télécinémas (DVD NTSC) retrouvent leurs images d'origine au lieu d'être désentrelacés. Nécessite Désentrelacer."
        }
        Msg::CfgDaemonAuthToken => "Jeton d'accès du daemon",
        Msg::CfgDaemonAllowInsecureLan => "Autoriser une écoute LAN non sécurisée (HTTP clair)",
        Msg::CfgDaemonBehindProxy => "Derrière un reverse proxy",
        Msg::DaemonLegacyConsent => {
            "Le daemon était désactivé. Son démarrage peut reprendre les conversions enregistrées. Lancez `av1converter --start` une fois pour continuer."
        }
        Msg::DaemonManualLan => {
            "Le démarrage automatique nécessite une adresse de bouclage. Lancez `av1converter --start` pour écouter sur le réseau."
        }
        Msg::DaemonListening => "Daemon à l'écoute sur",
        Msg::DaemonPublicHttp => {
            "Attention : ce daemon exposé au réseau utilise HTTP sans chiffrement. Placez-le derrière HTTPS ou limitez-le à un réseau fiable."
        }
        Msg::DaemonPublicHttpRefused => {
            "Refus d'une écoute hors loopback en HTTP clair. Définissez daemon.allow_insecure_lan = true pour accepter, ou écoutez sur 127.0.0.1 derrière un reverse proxy HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "Aucun jeton d'accès robuste n'était défini : un jeton a été généré et enregistré dans la configuration. Le daemon le lit depuis celle-ci."
        }
        Msg::EncoderUnavailable => {
            "Attention : l'encodeur sélectionné est absent de cette version de FFmpeg ; tous les encodages échoueront."
        }
        Msg::ConfigUnreadableRefused => {
            "Impossible de lire config.toml ; corrigez-le ou supprimez-le, puis réessayez"
        }
        Msg::DaemonShuttingDown => "Arrêt en cours, interruption de l'encodage actuel...",
        Msg::DaemonStarted => "Daemon démarré en arrière-plan",
        Msg::DaemonStartFailed => "Échec du démarrage du daemon ; consultez le journal dans",
        Msg::DaemonAlreadyRunning => "Le daemon est déjà en cours d'exécution",
        Msg::DaemonRefusedTuiEncoding => {
            "Une TUI (pid {pid}) est en cours d'encodage. Terminez-la ou quittez-la avant de démarrer le daemon."
        }
        Msg::DaemonRunning => "Le daemon est en cours d'exécution",
        Msg::DaemonNotRunning => "Le daemon n'est pas en cours d'exécution",
        Msg::DaemonStopped => "Daemon arrêté",
        Msg::DaemonStopFailed => "Échec de l'arrêt du daemon :",
        Msg::DaemonStopHint => "Arrêtez-le avec : av1converter --stop",
        Msg::DaemonServiceInstalled => "Le daemon démarrera à la connexion",
        Msg::DaemonServiceStillStarting => {
            "Le daemon démarre encore ; lancez av1converter --status dans un instant pour le vérifier."
        }
        Msg::DaemonServiceUninstalled => "Le daemon ne démarrera plus à la connexion",
        Msg::DaemonServiceFailed => "Impossible de mettre à jour le démarrage automatique :",
        Msg::DaemonServiceUnsupported => {
            "Le démarrage à la connexion n'est pris en charge que sous Linux (systemd) et macOS"
        }
        Msg::DaemonServiceLingerHint => {
            "Sur une machine sans session graphique : loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Démarre à la connexion",
        Msg::DaemonAutostartOff => "Ne démarre pas à la connexion",
        Msg::ClearFinished => "Effacer les terminés",
        Msg::SelectFolderRecursive => "Sélectionner un dossier (récursif)",
        Msg::TracksLocked => {
            "Cette tâche est déjà en cours d'encodage — les pistes ne sont plus modifiables."
        }
        Msg::ApplyRemaining => "Appliquer aux fichiers restants",
        Msg::TracksApplied => "Appliqué à {n} fichiers",
        Msg::SelectAll => "Tout sélectionner",
        Msg::ClearAll => "Tout désélectionner",
        Msg::RemovedFinished => "{n} tâche(s) terminée(s) retirée(s)",
        Msg::NothingAdded => "Rien n'a été ajouté",
        Msg::RemoveFromQueue => "Retirer de la file",
        Msg::GroupGeneral => "Général",
        Msg::GroupQuality => "Qualité",
        Msg::GroupPerformance => "Performance",
        Msg::GroupAudio => "Audio",
        Msg::GroupDaemon => "Daemon",
        Msg::GroupVideo => "Image",
        Msg::PictureCropped => "recadré en {width}×{height}",
        Msg::PictureDeinterlaced => "désentrelacé",
        Msg::PictureInverseTelecined => "télécinéma inverse appliqué",
        Msg::GroupRateFactors => "Facteurs de qualité",
        Msg::CfgOutputDirectory => "Dossier de sortie",
        Msg::CfgSelectAllFallback => "Sélectionner toutes les pistes en repli",
        Msg::CfgAudioModeOpus => "Convertir en Opus",
        Msg::RestartRequired => "Nécessite le redémarrage du daemon.",
        Msg::DeleteSourceWarning => {
            "Permanent : après validation de la qualité vidéo, la source est supprimée. Audio, sous-titres et métadonnées ne sont pas vérifiés."
        }
        Msg::BackToQueue => "Retour à la file",
        Msg::ConfirmTracks => "Confirmer les pistes",
        Msg::ErrOutsideBrowseRoot => "Ce chemin est en dehors du dossier de navigation configuré.",
        Msg::ErrPathMissing => "Ce chemin n'existe pas.",
        Msg::ErrNotVideoFile => "Ce fichier n'est pas un fichier vidéo.",
        Msg::ErrNotDirectory => "Ce chemin n'est pas un dossier.",
        Msg::ErrReadDirectory => "Le dossier ne peut pas être lu : {error}",
        Msg::ErrJobEncoding => "Ce fichier est déjà en cours d'encodage.",
        Msg::ErrJobNotEditable => "Ce fichier est en cours d'encodage ou déjà terminé.",
        Msg::ErrTargetChanged => {
            "Le codec de sortie a changé dans les réglages. Vérifiez à nouveau ce fichier avant l'encodage."
        }
        Msg::ErrJobRipping => "Ce fichier est en cours d'extraction depuis le disque.",
        Msg::ErrExperimentalSource => {
            "H.266 n'accepte ni les titres de disque, ni les remux, ni ce type de Dolby Vision. Choisissez un encodeur AV1 dans les réglages pour ce fichier."
        }
        Msg::ErrExperimentalDisc => {
            "Les titres de disque ne peuvent être encodés qu'en AV1. Terminez-les ou retirez-les avant de choisir un codec expérimental, ou choisissez un encodeur AV1 pour les extraire."
        }
        Msg::ErrCodecChecking => {
            "Vérification en cours : FFmpeg peut-il écrire {codec} en {container} ? Réessayez dans un instant."
        }
        Msg::ErrCodecUnavailable => {
            "Le FFmpeg du démon ne peut pas écrire de fichier {codec} utilisable en {container}. Installez une version compatible et redémarrez le démon, ou choisissez un autre format."
        }
        Msg::EncoderSvtAv2 => "AV2 (expérimental)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · SDR uniquement. Lecture limitée. Original conservé. Nécessite une version compatible de FFmpeg avec correctifs."
        }
        Msg::Av2Notice => {
            "AV2 (expérimental) · MP4 · SDR uniquement. Lecture limitée. Original conservé."
        }
        Msg::ErrAv2Source => "AV2 nécessite un fichier SDR sans remux ni extraction de disque.",
        Msg::ErrAv2Movie => "Échec de la validation MP4 AV2. Original conservé.",
        Msg::EncoderVvenc => "H.266 / VVC (expérimental)",
        Msg::CfgVvcPreset => "Préréglage VVC",
        Msg::CfgVvcQp => "QP VVC",
        Msg::DescVvenc => {
            "Bien plus lent qu'AV1 et seulement parfois plus petit. Ne supprime jamais la source."
        }
        Msg::DescVvcPreset => {
            "0 est le plus rapide ; 4 est le plus lent et compresse le mieux. Par défaut : 2."
        }
        Msg::DescVvcQp => {
            "Qualité fixe de 0 à 63. Une valeur plus basse donne une meilleure qualité et un fichier plus gros. Par défaut : 24."
        }
        Msg::ProbeChecking => "Le démon vérifie ce que son FFmpeg peut écrire.",
        Msg::ProbeMissingEncoder => "Le FFmpeg du démon n'inclut pas cet encodeur.",
        Msg::ProbeDecodeFailed => {
            "Le FFmpeg du démon ne peut pas décoder ce format ; le résultat ne pourrait donc pas être vérifié."
        }
        Msg::ProbeFailed => "Un encodage d'essai dans ce conteneur a échoué sur le démon.",
        Msg::VvcNotice => {
            "Encodage expérimental H.266 / VVC : lent et pris en charge par peu de lecteurs. La source est toujours conservée."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 ne peut pas conserver le Dolby Vision. La sortie utilise l'image standard contenue dans ce fichier."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 ne peut pas conserver le Dolby Vision. Ce fichier de profil 5 est converti en HDR10 sur le GPU et n'est pas vérifié avec VMAF."
        }
        Msg::ErrScanRunning => "Une autre analyse récursive de dossiers est déjà en cours.",
        Msg::ErrScanDiscFirst => "Analysez le disque avant d'en extraire les titres.",
        Msg::ErrAutostartLocalOnly => {
            "Le démarrage automatique ne peut être modifié que depuis la machine qui exécute le démon."
        }
        Msg::ErrIo => "Erreur d'E/S pendant '{operation}' sur '{path}' : {message}",
        Msg::ErrAnalysisFailed => "Échec de l'analyse vidéo : {message}",
        Msg::ErrConfigFailed => "Erreur de configuration : {message}",
        Msg::ErrVmafFailed => "Échec du calcul VMAF : {message}",
        Msg::ErrParseFailed => "Erreur d'analyse dans {context} : {message}",
        Msg::ErrCommandFailed => "Échec de l'exécution de la commande : {message}",
        Msg::ErrAnalysisPanicked => "L'analyse a planté sur {path}",
        Msg::ErrNoVideoStream => "Le fichier ne contient aucun flux vidéo",
        Msg::ErrMissingDecoder => {
            "Ce FFmpeg ne peut pas décoder {codec}. Installez une version complète de FFmpeg, puis ajoutez de nouveau le fichier"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "La source a changé depuis son analyse ; retirez-la et ajoutez-la de nouveau"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "La source a changé pendant la préparation de la tâche ; retirez-la et ajoutez-la de nouveau"
        }
        Msg::ErrSourceHoldFailed => "Impossible de garder le fichier source ouvert : {error}",
        Msg::ErrOutputIsInput => {
            "Le chemin de sortie est identique au fichier d'entrée ; vérifiez le suffixe et le conteneur"
        }
        Msg::ErrOutputExists => "Le fichier de sortie existe déjà et ne sera pas écrasé",
        Msg::ErrOutputAppeared => {
            "Le fichier de sortie est apparu pendant l'encodage et ne sera pas écrasé"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg s'est arrêté {missing}s avant les {duration}s de la source tout en signalant une réussite"
        }
        Msg::ErrFfmpegFailed => "Échec de FFmpeg ({status})",
        Msg::ErrPathNotUtf8 => "Le chemin du fichier n'est pas de l'UTF-8 valide : {path}",
        Msg::ErrEncodePanicked => "L'encodage a planté sur {path}",
        Msg::Browse => "Parcourir…",
        Msg::RemoveRipPrompt => "Retirer cette tâche ? Le fichier extrait du disque sera supprimé.",
        Msg::ClearFinishedRipPrompt => {
            "Retirer les tâches terminées ? Les fichiers extraits du disque parmi elles seront supprimés."
        }
        Msg::TerminalTooSmall => {
            "Terminal trop petit. Redimensionnez-le à au moins {w} × {h}. Appuyez sur q pour quitter."
        }
        Msg::DaemonVersionMismatch => {
            "Le daemon en cours d'exécution est en version {daemon}, cette TUI est en {tui}. Lancez `av1converter --restart`."
        }
        Msg::DaemonUnreachable => {
            "Le daemon est en cours d'exécution mais ne répond pas sur {addr}."
        }
        Msg::DaemonUnreachableRetrying => "Daemon injoignable, nouvelle tentative…",
        Msg::DaemonTokenRejected => {
            "Le daemon a refusé le jeton d'accès de cette TUI. Vérifiez `daemon.auth_token` dans config.toml."
        }
        Msg::JobRemovedByDaemon => "Cette tâche n'est plus dans la file du daemon.",
        Msg::TracksNotConfirmed => {
            "Les modifications des pistes ne sont pas encore appliquées. Rouvrez le fichier et appuyez sur Entrée."
        }
        Msg::NoAudioSelected => "Aucune piste audio sélectionnée : la sortie sera muette.",
        Msg::DaemonRestartedEditDiscarded => {
            "Le daemon a redémarré ; la sélection des pistes a été abandonnée."
        }
        Msg::DaemonRequestFailed => "Le daemon n'a pas répondu : {error}",
        Msg::HostSettingsReadOnly => {
            "Les paramètres de l'hôte sont en lecture seule : le daemon voit cette TUI comme un client distant."
        }
        Msg::DepsTitle => "Dépendances",
        Msg::DepFfmpeg => "FFmpeg et FFprobe (8.0+)",
        Msg::DepHevc => "Décodeur HEVC (H.265)",
        Msg::DepH264 => "Décodeur H.264",
        Msg::DepVc1 => "Décodeur VC-1",
        Msg::DepSvtAv1 => "Encodeur SVT-AV1",
        Msg::DepVmaf => "Vérification VMAF",
        Msg::DepOpus => "Transcodification audio Opus",
        Msg::DepLibplacebo => "libplacebo (mappage des tons DV profil 5)",
        Msg::DepMakemkv => "MakeMKV (extraction de disques)",
        Msg::DepInstalled => "Installé",
        Msg::DepMissing => "Manquant",
        Msg::DepCopyCommand => "Copier la commande",
        Msg::DepCopied => "Commande copiée dans le presse-papiers",
        Msg::DepNoCommand => {
            "Pas d'installation en une ligne sur cette plateforme — voir la documentation"
        }
        Msg::Retry => "Réessayer",
        Msg::RetryAll => "Tout réessayer",
        Msg::RetryRefused => "Fichiers impossibles à relancer : {n}",
        Msg::ErrJobNotEncoding => "Ce fichier n’est pas en cours d’encodage.",
        Msg::SkipFile => "Ignorer le fichier en cours",
        Msg::SkipFilePrompt => "Arrêter l’encodage de {file} ? Les autres fichiers continuent.",
        Msg::CopyPath => "Copier le chemin de sortie",
        Msg::PathCopied => "Chemin de sortie copié",
        Msg::FinishedWithErrors => "Terminé avec des erreurs",
        Msg::ApplyRemainingPrompt => {
            "Utiliser ces choix pour ce fichier et {n} autres, puis les mettre en file ? Les pistes sont associées par position."
        }
        Msg::ApplyRemainingDiffers => {
            "Fichiers aux pistes différentes : {m}. Vérifiez-les d’abord."
        }
        Msg::ValueNone => "Aucun",
        Msg::DescRateFactorAuto => {
            "Point de départ du CRF automatique, qui cherche la valeur la plus haute atteignant le seuil VMAF."
        }
        Msg::ValueNotSet => "Non défini",
        Msg::ValueUnrestricted => "Sans restriction",
        Msg::ValueSystemTemp => "Dossier temporaire du système",
        Msg::ValueAllTracks => "Toutes les pistes",
        Msg::DescLanguage => "Langue de l’interface et des messages du daemon.",
        Msg::DescEncoder => {
            "SVT-AV1 utilise le processeur. Les autres exigent un GPU NVIDIA, Intel ou AMD compatible."
        }
        Msg::DescBorders => "Style des coins des panneaux et des dialogues.",
        Msg::DescSvtPreset => {
            "0 est le plus lent et compresse le mieux ; 13 est le plus rapide. Par défaut : 4."
        }
        Msg::DescNvencPreset => {
            "p1 est le plus rapide ; p7 est le plus lent et offre la meilleure qualité. Par défaut : p4."
        }
        Msg::DescQualityPreset => {
            "Une qualité supérieure produit des fichiers plus gros. Personnalisé permet de régler chaque résolution."
        }
        Msg::DescVmafEnabled => {
            "Compare chaque sortie à sa source après l’encodage. Nécessaire au CRF automatique et à la suppression des sources."
        }
        Msg::DescVmafThreshold => {
            "Score minimal, de 0 à 100, pour la moyenne comme pour la pire image échantillonnée. Par défaut : 90."
        }
        Msg::DescRateFactor => {
            "Des valeurs plus basses donnent une meilleure qualité et des fichiers plus gros."
        }
        Msg::DescFilmGrain => "Intensité du grain de film recréé, de 0 (désactivé) à 50.",
        Msg::DescOutputSuffix => "Ajouté à la fin des noms des fichiers de sortie.",
        Msg::DescOutputContainer => "Format des nouveaux fichiers de sortie.",
        Msg::DescSameDirectory => {
            "Enregistre chaque sortie à côté de sa source. Sinon, utilise le dossier de sortie."
        }
        Msg::DescOutputDirectory => {
            "Dossier existant pour les sorties non enregistrées à côté de la source. Les extractions de disque l’utilisent toujours."
        }
        Msg::DescTrackLanguages => {
            "Codes de langue séparés par des virgules, par exemple eng, ita. Les pistes correspondantes sont sélectionnées."
        }
        Msg::DescSelectAllFallback => {
            "Si aucune piste ne correspond, les sélectionne toutes. Sinon, garde la première piste audio et aucun sous-titre."
        }
        Msg::DescAudioMode => {
            "Le réglage initial des nouveaux fichiers. Vous pouvez le changer pour chaque piste."
        }
        Msg::DescOpusBitrate => {
            "La stéréo utilise deux fois cette valeur et le 5.1 six fois. Par défaut : 64."
        }
        Msg::DescSkipOpus => "Copie les pistes Opus au lieu de les réencoder.",
        Msg::DescCrop => "Détecte les bandes noires et les supprime.",
        Msg::DescDeinterlace => {
            "Détecte la vidéo entrelacée, courante sur les DVD, et la convertit en images complètes."
        }
        Msg::DescDiscRipsOnly => {
            "Les fichiers que vous ajoutez ne sont ni recadrés ni désentrelacés."
        }
        Msg::DescBindAddress => {
            "Adresse sur laquelle le daemon écoute. 127.0.0.1 n’autorise que cet ordinateur."
        }
        Msg::DescPort => "Port sur lequel le daemon écoute. Par défaut : 8399.",
        Msg::DescBrowseRoot => {
            "Seuls les fichiers de ce dossier peuvent être parcourus ou convertis. Obligatoire pour l’accès réseau."
        }
        Msg::DescAccessToken => {
            "Mot de passe utilisé par les clients pour se connecter au daemon. Créé automatiquement. Laissez vide pour garder l’actuel."
        }
        Msg::InsecureLanWarning => {
            "Si activé avec une adresse d’écoute réseau, d’autres appareils peuvent atteindre le daemon et le jeton d’accès circule en clair."
        }
        Msg::DescBehindProxy => {
            "À activer si un reverse proxy sur cet ordinateur redirige vers le daemon. Tous les clients comptent alors comme distants : les paramètres Daemon et Disque passent en lecture seule ici aussi. Pour désactiver, arrêtez le daemon et modifiez config.toml."
        }
        Msg::DescMakemkvconPath => {
            "Emplacement de makemkvcon. Laissez vide pour le trouver automatiquement."
        }
        Msg::DescStagingDirectory => "Où les titres extraits attendent d’être encodés.",
        Msg::EditValue => "Saisir la valeur",
        Msg::InvalidNumber => "Saisissez un nombre compris entre {min} et {max}",
        Msg::InvalidWholeNumber => "Saisissez un nombre entier compris entre {min} et {max}",
        Msg::NextSection => "Section suivante",
        Msg::PreviousSection => "Section précédente",
        Msg::ShowHidden => "Afficher les masqués",
        Msg::HideHidden => "Masquer les masqués",
        Msg::Search => "Rechercher",
        Msg::RemoveFromList => "Retirer de la liste",
        Msg::WorkContinues => {
            "Le travail continue en arrière-plan. Lancez av1converter pour le voir ou av1converter --stop pour l’arrêter."
        }
        Msg::FinishingRequests => {
            "En attente de la prise en compte des derniers changements par le daemon. Ctrl+C pour ne plus attendre."
        }
        Msg::ExitAppAllPrompt => {
            "Les paramètres non enregistrés et les fichiers ou pistes non confirmés seront perdus. Quitter quand même ?"
        }
        Msg::Help => "Aide",
        Msg::HelpShiftNote => "Les majuscules nécessitent Maj.",
        Msg::FirstLast => "Premier / dernier",
        Msg::TenRows => "Avancer de 10 lignes",
    }
}
