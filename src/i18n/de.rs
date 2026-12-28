use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Navigieren",
        Msg::MoveUp => "Nach oben",
        Msg::Select => "Auswählen",
        Msg::Proceed => "Weiter",
        Msg::Back => "Zurück",
        Msg::Toggle => "Umschalten",
        Msg::Quit => "Beenden",
        Msg::Continue => "Fortfahren",
        Msg::Cancel => "Abbrechen",
        Msg::Confirm => "Bestätigen",
        Msg::NewConversion => "Neue Konvertierung",
        Msg::Adjust => "Anpassen",
        Msg::EditText => "Text bearbeiten",
        Msg::Save => "Speichern",
        Msg::SwitchPanel => "Bereich wechseln",
        Msg::SwitchMode => "Modus wechseln",
        Msg::AllAudio => "Alle Audio",
        Msg::AllSubs => "Alle Untertitel",
        Msg::CopyTracks => "Kopieren",
        Msg::ToOpus => "Zu Opus",
        Msg::AllOpus => "Alles zu Opus",
        Msg::AddToQueue => "Zur Warteschlange hinzufügen",
        Msg::AlreadyOpus => "bereits Opus",
        Msg::SubtitleNotIncluded => "nicht enthalten: vom Container nicht unterstützt",
        Msg::OpusUnavailable => "libopus fehlt",
        Msg::AudioMode | Msg::AudioTracks => "Audiospuren",
        Msg::OpusBitratePerChannel => "Opus kbps pro Kanal",
        Msg::SkipAlreadyOpus => "Bereits in Opus vorliegende Spuren überspringen",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Ordner öffnen",
        Msg::SelectThisFolder => "Diesen Ordner wählen",
        Msg::SelectCurrentFolder => "Aktuellen Ordner wählen",
        Msg::SwitchFile => "Datei wechseln",
        Msg::Cancelling => "Wird abgebrochen…",
        Msg::MenuTitle => "Menü",
        Msg::AppTitle => "AV1-Videokonverter",
        Msg::Connected => "Verbunden",
        Msg::Disconnected => "Getrennt",
        Msg::QueueEmpty => "Warteschlange leer",
        Msg::SelectedFile => "Ausgewählte Datei",
        Msg::Session => "Sitzung",
        Msg::DiscActivity => "Disc-Vorgang läuft",
        Msg::VerificationFailed => "Prüfung fehlgeschlagen",
        Msg::HomeOpenFile => "Videodatei öffnen",
        Msg::HomeOpenFolderRecursive => "Ordner öffnen (rekursiv)",
        Msg::HomeRipDisc => "DVD / Blu-ray auslesen",
        Msg::DiscSelectDrive => "Laufwerk wählen",
        Msg::DiscSelectTitles => "Titel wählen",
        Msg::DiscNothingSelected => "Markieren Sie vor dem Auslesen einen Titel mit der Leertaste.",
        Msg::DiscOpenFolder => "Disc-Ordner öffnen…",
        Msg::DiscSelectFolder => "Disc-Ordner wählen",
        Msg::DiscScanThisFolder => "Diese Disc lesen",
        Msg::DiscScanThisImage => "Disc-Abbild lesen",
        Msg::DiscScanning => "Disc wird gelesen…",
        Msg::DiscDiscovering => "Optische Laufwerke werden gesucht…",
        Msg::DiscNoTitles => "Keine Titel auf dieser Disc gefunden",
        Msg::DiscRipAction => "Auslesen",
        Msg::DiscChapterCount => "{n} Kapitel",
        Msg::StatusRipping => "Wird ausgelesen",
        Msg::DiscNotInstalled => {
            "MakeMKV wurde nicht gefunden. Installieren Sie es von makemkv.com oder tragen Sie makemkvcon_path unter [disc] in config.toml ein."
        }
        Msg::DiscNoDrive => "Kein optisches Laufwerk gefunden",
        Msg::DiscDriveEmpty => {
            "Das Laufwerk ist leer. Legen Sie eine Disc ein und versuchen Sie es erneut."
        }
        Msg::DiscPermissionDenied => {
            "Das Laufwerk konnte nicht geöffnet werden: Zugriff verweigert. Fügen Sie Ihren Benutzer unter Linux der Gruppe „cdrom“ hinzu."
        }
        Msg::DiscKeyExpired => {
            "Der Blu-ray-Schlüssel von MakeMKV ist abgelaufen. Erneuern Sie ihn in MakeMKV; das ist kein Fehler dieses Programms. DVDs sind nicht betroffen."
        }
        Msg::DiscUnreadable => {
            "Die Disc konnte nicht gelesen werden. Sie ist möglicherweise beschädigt, nicht unterstützt oder wurde ausgeworfen."
        }
        Msg::DiscInsufficientSpace => {
            "Nicht genug freier Speicher im Zwischenordner für diesen Titel"
        }
        Msg::DiscChanged => {
            "Die Disc im Laufwerk ist nicht die zuvor gelesene. Lesen Sie sie erneut ein."
        }
        Msg::DiscNoDestination => {
            "Legen Sie vor dem Auslesen einen Ausgabeordner in den Einstellungen fest: Die Kodierung kann nicht in den Zwischenordner geschrieben werden."
        }
        Msg::DiscNotADiscFolder => {
            "Das ist keine kopierte Disc: Wählen Sie einen Ordner mit VIDEO_TS oder BDMV oder ein ISO-Abbild."
        }
        Msg::DiscFailedPrefix => "MakeMKV meldet",
        Msg::Configuration => "Konfiguration",
        Msg::EncoderLabel => "Encoder",
        Msg::VmafDisabled => "VMAF-Qualitätsprüfung deaktiviert",
        Msg::VmafEnabledOpen => "VMAF-Qualitätsprüfung aktiv (Schwelle: ",
        Msg::DepsNotAvailable => "Erforderliche Abhängigkeiten nicht verfügbar",
        Msg::CurrentDirectory => "Aktueller Ordner",
        Msg::SelectVideoFile => "Videodatei wählen",
        Msg::SelectFolder => "Ordner wählen",
        Msg::SelectedCount => "{n} ausgewählt",
        Msg::NoVideoFiles => "Keine Videodateien in diesem Ordner gefunden",
        Msg::ScanningFiles => "Dateien werden durchsucht…",
        Msg::ConfirmSelection => "Auswahl bestätigen",
        Msg::Files => "Dateien",
        Msg::FilesSelectedCount => "{n} Dateien ausgewählt",
        Msg::FileLabel => "Datei",
        Msg::ResolutionLabel => "Auflösung",
        Msg::TypeLabel => "Typ",
        Msg::ModeLabel => "Modus",
        Msg::OutputFileLabel => "Ausgabedatei",
        Msg::RemuxOnly => "Nur Remux (Video kopieren)",
        Msg::EncodeVideo => "Video kodieren (AV1)",
        Msg::VideoInfo => "Video-Info",
        Msg::ScrollDetails => "Details scrollen",
        Msg::DiscOperationRunning => "Es läuft bereits ein Disc-Vorgang",
        Msg::DetectingEncoder => "AV1-Encoder wird erkannt…",
        Msg::SubtitleTracks => "Untertitelspuren",
        Msg::SpaceToToggle => "Leertaste zum Umschalten",
        Msg::ForcedTag => "Erzwungen",
        Msg::Unknown => "Unbekannt",
        Msg::DvDialogTitle => "Dolby-Vision-Quelle",
        Msg::DvDialogPrompt => "Diese Datei enthält Dolby Vision. Wie soll sie konvertiert werden?",
        Msg::DvOptionKeep => "AV1 mit Dolby Vision (Profil 10)",
        Msg::DvOptionKeepDesc => "Behält die dynamischen Metadaten im AV1-Stream",
        Msg::DvOptionHdr10 => "AV1 mit echtem HDR10",
        Msg::DvOptionHdr10Desc => "Entfernt die DV-Ebene, behält statische HDR10-Metadaten",
        Msg::DvP5Warning => {
            "Profil 5 hat keine HDR10-Basisebene: DV behalten erfordert einen DV-fähigen Player; HDR10 nutzt GPU-Tone-Mapping (Vulkan)."
        }
        Msg::DvRecommended => "empfohlen",
        Msg::DvRequiresSvt => "Dolby-Vision-Passthrough erfordert den SVT-AV1-Encoder",
        Msg::DvModeHelp => "DV-Modus",
        Msg::DvKeptTag => "beibehalten",
        Msg::DvConvertedTag => "zu HDR10",
        Msg::UseRecommended => "Empfehlung verwenden",
        Msg::AnalyzingFilesTitle => "Dateien werden analysiert...",
        Msg::Encoding => "Kodierung",
        Msg::ConversionQueue => "Konvertierungswarteschlange",
        Msg::Waiting => "Warten...",
        Msg::Complete => "Fertig!",
        Msg::StatusAnalyzing => "Wird analysiert...",
        Msg::StatusConfiguring => "Spurauswahl ausstehend",
        Msg::StatusReady => "Bereit",
        Msg::StatusVerifying => "Qualität wird geprüft...",
        Msg::StatusSearching => "CRF wird gesucht...",
        Msg::StatusDone => "Fertig",
        Msg::Elapsed => "Verstrichen",
        Msg::Eta => "Restzeit",
        Msg::Cancelled => "Abgebrochen",
        Msg::Error | Msg::Errors => "Fehler",
        Msg::ConversionComplete => "Konvertierung abgeschlossen!",
        Msg::Success => "Erfolg",
        Msg::QualityWarning => "Qualitätswarnung",
        Msg::SourceLabel => "Quelle",
        Msg::OutputLabel | Msg::GroupOutput => "Ausgabe",
        Msg::ReductionLabel => "Reduzierung",
        Msg::SizeIncrease => "Größenzunahme",
        Msg::SourceFileDeleted => "Quelldatei gelöscht",
        Msg::SourceKept | Msg::SourceKeptTag => "Quelle behalten",
        Msg::KeepDvConverted => "Dolby Vision wurde in HDR10 umgewandelt",
        Msg::KeepAudioTranscoded => "Audio wurde neu kodiert und VMAF prüft es nicht",
        Msg::KeepSubtitleChanged => {
            "eine gewählte Untertitelspur wurde umgewandelt oder ausgelassen"
        }
        Msg::KeepDvProfile7 => "die Dolby-Vision-Profil-7-Erweiterungsebene wird nicht übernommen",
        Msg::KeepChromaOrBitDepth => {
            "Chroma oder Bittiefe können durch die 4:2:0-10-Bit-Kodierung verringert werden"
        }
        Msg::KeepStreamsUnchecked => "die Quellstreams konnten nicht geprüft werden",
        Msg::KeepExtraStreams => {
            "die Quelle hat Video- oder Datenstreams, die die Ausgabe nicht enthält"
        }
        Msg::KeepAttachments => "Cover oder Anhänge werden nicht in die Ausgabe übernommen",
        Msg::KeepCancelled => "Abbruch wurde angefordert",
        Msg::KeepOutputChanged => "die kodierte Ausgabe hat sich vor dem Löschen geändert",
        Msg::KeepFlushFailed => {
            "die kodierte Ausgabe konnte nicht auf die Festplatte geschrieben werden"
        }
        Msg::KeepSymlink => "die Quelle ist eine symbolische Verknüpfung",
        Msg::KeepSourceChanged => "die Quelle hat sich während des Auftrags geändert",
        Msg::KeepDeleteFailed => "das Löschen der Quelle ist fehlgeschlagen",
        Msg::KeepLedgerUnwritable => "das Löschprotokoll konnte nicht geschrieben werden",
        Msg::KeepPictureProcessed => "die Ausgabe wurde beschnitten oder deinterlaced",
        Msg::KeepHdr10PlusDropped => {
            "seine dynamischen HDR10+-Metadaten werden nicht in die Ausgabe übernommen"
        }
        Msg::TimeLabel => "Zeit",
        Msg::ResultTitle => "Ergebnis",
        Msg::Summary => "Zusammenfassung",
        Msg::Results => "Ergebnisse",
        Msg::Converted => "Konvertiert",
        Msg::Skipped => "Übersprungen",
        Msg::TotalSpaceSaved => "Insgesamt gespart",
        Msg::TotalSpaceIncreased => "Gesamte Größenzunahme",
        Msg::TotalTime => "Gesamtzeit",
        Msg::ThresholdLabel => "Schwelle",
        Msg::SourceDeletedTag => "Quelle gelöscht",
        Msg::QualExcellent => "Ausgezeichnet",
        Msg::QualVeryGood => "Sehr gut",
        Msg::QualGood => "Gut",
        Msg::QualFair => "Ausreichend",
        Msg::QualPoor => "Mangelhaft",
        Msg::QualBad => "Schlecht",
        Msg::CancelEncodingTitle => "Kodierung abbrechen",
        Msg::CancelEncodingPrompt => {
            "Laufende Kodierung abbrechen? Wartende Aufträge werden ebenfalls abgebrochen."
        }
        Msg::CancelDiscTitle => "Disc-Vorgang abbrechen",
        Msg::CancelDiscPrompt => "Das laufende Lesen oder Auslesen der Disc abbrechen?",
        Msg::ExitAppTitle => "Anwendung beenden",
        Msg::ExitAppPrompt => {
            "Nicht bestätigte Dateien oder Spuren gehen verloren. Trotzdem beenden?"
        }
        Msg::ExitAppUnsavedPrompt => {
            "Ungespeicherte Einstellungen gehen verloren. Trotzdem beenden?"
        }
        Msg::DiscardConfigTitle => "Änderungen verwerfen",
        Msg::DiscardConfigPrompt => {
            "Es gibt ungespeicherte Änderungen. Verwerfen und zum Hauptmenü zurückkehren?"
        }
        Msg::CancelAnalysisTitle => "Analyse abbrechen",
        Msg::CancelAnalysisPrompt => "Die Analyse der übrigen Dateien abbrechen?",
        Msg::FinishResetPrompt => "Warteschlange leeren und zum Startbildschirm zurückkehren?",
        Msg::Yes => "Ja",
        Msg::No => "Nein",
        Msg::Settings => "Einstellungen",
        Msg::SavedExclaim => "Gespeichert!",
        Msg::UnsavedChanges => "Ungespeicherte Änderungen",
        Msg::InvalidAddress => "Geben Sie eine gültige IP-Adresse ein",
        Msg::InvalidPort => "Geben Sie einen Port von 1 bis 65535 ein",
        Msg::InvalidContainer => "Der Container muss mkv, mp4 oder webm sein",
        Msg::InvalidAuthToken => {
            "Das Zugriffstoken darf nur druckbare ASCII-Zeichen ohne Leerzeichen enthalten"
        }
        Msg::OutputDirectoryMissing => {
            "Gespeichert, aber der Ausgabeordner existiert nicht: Kodierungen und ausgelesene Discs, die dorthin geschrieben werden, schlagen fehl, bis er angelegt oder geändert wird"
        }
        Msg::OutputDirectoryInvalid => "Der Ausgabeordner muss ein vorhandener Ordner sein",
        Msg::BrowseRootRequired => {
            "Für einen Bind außerhalb von Loopback ist ein Daemon-Basisordner (daemon.browse_root) erforderlich"
        }
        Msg::QueueUnreadable => {
            "Die gespeicherte Warteschlange war nicht lesbar; ihr Inhalt wurde in {path} aufbewahrt"
        }
        Msg::BrowseRootInvalid => "Der Daemon-Basisordner muss ein vorhandener Ordner sein",
        Msg::StagingDirectoryInvalid => {
            "Der Zwischenordner für Discs muss ein vorhandener Ordner sein"
        }
        Msg::MakemkvconInvalid => {
            "Der MakeMKV-Pfad muss eine vorhandene Datei namens makemkvcon oder makemkvcon64 sein"
        }
        Msg::TokenTooShort => "Das Zugriffstoken muss mindestens 32 Zeichen enthalten",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "Der Ausgabeordner muss ein vorhandener Ordner im Daemon-Basisordner sein"
        }
        Msg::SettingsRestoreFailed => {
            "Die Einstellungen wurden abgelehnt, stehen aber noch in config.toml: die vorherigen Einstellungen konnten nicht zurückgeschrieben werden"
        }
        Msg::BrowseRootExcludesJobs => {
            "Der neue Basisordner schließt einen oder mehrere Aufträge in der Warteschlange aus"
        }
        Msg::QueuedRipsNeedOutputDirectory => {
            "Ausgelesene Discs in der Warteschlange benötigen einen Ausgabeordner"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "Ausgelesene Discs in der Warteschlange liegen im aktuellen Staging-Ordner"
        }
        Msg::ThresholdTooLowToDelete => {
            "Ein VMAF-Schwellenwert von 0 belegt nichts: Erhöhen Sie ihn oder schalten Sie das Löschen der Quelle aus"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Spuren",
        Msg::CfgGroupDisc => "Disc",
        Msg::CfgVmafThreshold => "VMAF-Schwelle",
        Msg::CfgVmafEnabled => "VMAF aktiviert",
        Msg::CfgDeleteSource => "Quelle löschen bei VMAF-Erfolg",
        Msg::CfgCrfMode => "CRF-Auswahl",
        Msg::CrfModeFixed => "Fest",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automatisch",
        Msg::CrfModeHint => {
            "Automatisch kodiert kurze Ausschnitte mit mehreren CRF-Werten und wählt den höchsten, der die VMAF-Schwelle erreicht. Eine vollständige Kodierung, die sie verfehlt, wird einmal mit niedrigerem CRF wiederholt."
        }
        Msg::CfgSvtPreset => "SVT-AV1-Voreinstellung",
        Msg::CfgNvencPreset => "NVENC-Voreinstellung",
        Msg::CfgQualityPreset => "Qualitätsvoreinstellung",
        Msg::QpLow => "Niedrig",
        Msg::QpMedium => "Mittel",
        Msg::QpHigh => "Hoch",
        Msg::QpCustom => "Benutzerdefiniert",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Filmkorn",
        Msg::CfgQsvQuality => "QSV-Qualität",
        Msg::CfgAmfQuality => "AMF-Qualität",
        Msg::EncoderSvtAv1 => "SVT-AV1 (Software)",
        Msg::VmafMinScore => "(Min. {score})",
        Msg::CfgOutputSuffix => "Ausgabe-Suffix",
        Msg::CfgOutputContainer => "Ausgabecontainer",
        Msg::CfgSameDirectory => "Ausgabe im selben Ordner",
        Msg::CfgAudioLanguages => "Bevorzugte Audiosprachen",
        Msg::CfgSubtitleLanguages => "Bevorzugte Untertitelsprachen",
        Msg::CfgLanguage => "Sprache",
        Msg::GroupAppearance => "Darstellung",
        Msg::CfgTheme => "Farbschema",
        Msg::ThemePreview => "Vorschau des Farbschemas",
        Msg::ThemeHint => {
            "←/→ zeigt die Vorschau. Das Farbschema wird für dein Konto gespeichert, nicht für den Daemon."
        }
        Msg::CfgIcons => "Symbole",
        Msg::CfgBorders => "Rahmen",
        Msg::CfgMotion => "Aktivität animieren",
        Msg::BordersRounded => "Abgerundet",
        Msg::BordersPlain => "Schlicht",
        Msg::IconsHint => {
            "Nerd Font benötigt eine angepasste Schriftart in diesem Terminal. ASCII vereinfacht auch Rahmen und Satzzeichen."
        }
        Msg::MotionHint => "Animiert Vorgänge ohne Prozentangabe, etwa Analyse und Prüfung.",
        Msg::AppearanceLoadFailed => {
            "appearance.toml kann nicht geladen werden. Die Standarddarstellung wird verwendet."
        }
        Msg::AppearanceSaveFailed => {
            "appearance.toml konnte nicht gespeichert werden. Keine Einstellungen an den Daemon gesendet: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Darstellung lokal gespeichert. Daemon-Einstellungen nicht bestätigt: {error}"
        }
        Msg::SettingsSavePending => {
            "Speichervorgang läuft. Versuche es nach der Antwort des Daemons erneut."
        }
        Msg::CfgDaemonAutostart => "Beim Anmelden starten",
        Msg::CfgDaemonAutostartHint => {
            "Den Daemon bei der Anmeldung starten, um die Warteschlange ohne Öffnen der TUI fortzusetzen. Wird sofort übernommen, ohne Speichern."
        }
        Msg::CfgDaemonBindAddress => "Daemon-Bindungsadresse",
        Msg::CfgDaemonPort => "Daemon-Port",
        Msg::CfgDaemonBrowseRoot => "Daemon-Basisordner",
        Msg::CfgMakemkvconPath => "MakeMKV-Programm",
        Msg::CfgStagingDirectory => "Zwischenordner für Discs",
        Msg::CfgCrop => "Schwarze Balken entfernen",
        Msg::CfgDeinterlace => "Deinterlacing",
        Msg::CfgInverseTelecine => "Inverse Telecine",
        Msg::CfgDiscRipsOnly => "Nur Disc-Rips beschneiden/deinterlacen",
        Msg::CfgDeleteProcessedSource => "Beschnittene/deinterlacte Quellen löschen",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF vergleicht mit der gleich beschnittenen oder deinterlacten Quelle: Es kann nicht zeigen, dass der Beschnitt oder das Deinterlacing selbst richtig war."
        }
        Msg::CfgDeleteHdr10PlusSource => "HDR10+-Quellen löschen",
        Msg::DeleteHdr10PlusSourceWarning => {
            "Die AV1-Ausgabe enthält die dynamischen HDR10+-Metadaten nicht. Mit dem Löschen der Quelle gehen sie endgültig verloren."
        }
        Msg::Hdr10PlusDroppedHint => {
            "Die dynamischen HDR10+-Metadaten werden nicht in die Ausgabe übernommen."
        }
        Msg::InverseTelecineHint => {
            "Telecine-Filme (NTSC-DVD) erhalten ihre Originalbilder zurück, statt deinterlaced zu werden. Erfordert Deinterlacing."
        }
        Msg::CfgDaemonAuthToken => "Daemon-Zugriffstoken",
        Msg::CfgDaemonAllowInsecureLan => "Unsicheren LAN-Bind erlauben (Klartext-HTTP)",
        Msg::CfgDaemonBehindProxy => "Hinter einem Reverse-Proxy",
        Msg::DaemonLegacyConsent => {
            "Der Daemon war deaktiviert. Beim Start können gespeicherte Konvertierungen fortgesetzt werden. Führe einmal `av1converter --start` aus, um fortzufahren."
        }
        Msg::DaemonManualLan => {
            "Der automatische Start erfordert eine Loopback-Adresse. Starte den Daemon mit `av1converter --start` für den Netzwerkzugriff."
        }
        Msg::DaemonListening => "Daemon lauscht auf",
        Msg::DaemonPublicHttp => {
            "Warnung: Dieser im Netzwerk erreichbare Daemon verwendet unverschlüsseltes HTTP. Schalten Sie HTTPS davor oder nutzen Sie ihn nur in einem vertrauenswürdigen Netz."
        }
        Msg::DaemonPublicHttpRefused => {
            "Nicht-Loopback-Bind über Klartext-HTTP wird abgelehnt. Setzen Sie daemon.allow_insecure_lan = true, oder binden Sie an 127.0.0.1 hinter einem HTTPS-Reverse-Proxy."
        }
        Msg::DaemonTokenGenerated => {
            "Es war kein starkes Zugriffstoken gesetzt, daher wurde eines erzeugt und in der Konfiguration gespeichert. Der Daemon liest es von dort."
        }
        Msg::EncoderUnavailable => {
            "Warnung: Der gewählte Encoder fehlt in diesem FFmpeg-Build; jede Kodierung wird fehlschlagen."
        }
        Msg::ConfigUnreadableRefused => {
            "config.toml konnte nicht gelesen werden; korrigieren oder entfernen Sie die Datei und versuchen Sie es erneut"
        }
        Msg::DaemonShuttingDown => "Wird beendet, aktuelle Kodierung wird gestoppt...",
        Msg::DaemonStarted => "Daemon im Hintergrund gestartet",
        Msg::DaemonStartFailed => "Daemon konnte nicht gestartet werden; siehe Log unter",
        Msg::DaemonAlreadyRunning => "Daemon läuft bereits",
        Msg::DaemonRefusedTuiEncoding => {
            "Eine TUI (PID {pid}) kodiert gerade. Beende sie, bevor du den Daemon startest."
        }
        Msg::DaemonRunning => "Daemon läuft",
        Msg::DaemonNotRunning => "Daemon läuft nicht",
        Msg::DaemonStopped => "Daemon beendet",
        Msg::DaemonStopFailed => "Daemon konnte nicht beendet werden:",
        Msg::DaemonStopHint => "Beenden mit: av1converter --stop",
        Msg::DaemonServiceInstalled => "Daemon startet bei der Anmeldung",
        Msg::DaemonServiceStillStarting => {
            "Der Daemon startet noch; prüfen Sie ihn gleich mit av1converter --status."
        }
        Msg::DaemonServiceUninstalled => "Daemon startet nicht mehr bei der Anmeldung",
        Msg::DaemonServiceFailed => "Autostart konnte nicht geändert werden:",
        Msg::DaemonServiceUnsupported => {
            "Start bei Anmeldung wird nur unter Linux (systemd) und macOS unterstützt"
        }
        Msg::DaemonServiceLingerHint => {
            "Auf einem Rechner ohne grafische Sitzung: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Startet bei der Anmeldung",
        Msg::DaemonAutostartOff => "Startet nicht bei der Anmeldung",
        Msg::ClearFinished => "Fertige entfernen",
        Msg::SelectFolderRecursive => "Ordner wählen (rekursiv)",
        Msg::TracksLocked => {
            "Dieser Auftrag wird bereits kodiert — Spuren können nicht geändert werden."
        }
        Msg::ApplyRemaining => "Auf verbleibende Dateien anwenden",
        Msg::TracksApplied => "Auf {n} Dateien angewendet",
        Msg::SelectAll => "Alle auswählen",
        Msg::ClearAll => "Auswahl aufheben",
        Msg::RemovedFinished => "{n} fertige Aufträge entfernt",
        Msg::NothingAdded => "Nichts hinzugefügt",
        Msg::RemoveFromQueue => "Aus der Warteschlange entfernen",
        Msg::GroupGeneral => "Allgemein",
        Msg::GroupQuality => "Qualität",
        Msg::GroupPerformance => "Leistung",
        Msg::GroupAudio => "Audio",
        Msg::GroupDaemon => "Daemon",
        Msg::GroupVideo => "Bild",
        Msg::PictureCropped => "beschnitten auf {width}×{height}",
        Msg::PictureDeinterlaced => "deinterlaced",
        Msg::PictureInverseTelecined => "Inverse Telecine angewendet",
        Msg::GroupRateFactors => "Ratenfaktoren",
        Msg::CfgOutputDirectory => "Ausgabeordner",
        Msg::CfgSelectAllFallback => "Alle Spuren als Rückfall auswählen",
        Msg::CfgAudioModeOpus => "In Opus konvertieren",
        Msg::RestartRequired => "Erfordert einen Neustart des Daemons.",
        Msg::DeleteSourceWarning => {
            "Dauerhaft: Nach bestandener Videoqualitätsprüfung wird die Quelle gelöscht. Audio, Untertitel und Metadaten werden nicht geprüft."
        }
        Msg::BackToQueue => "Zurück zur Warteschlange",
        Msg::ConfirmTracks => "Spuren bestätigen",
        Msg::ErrOutsideBrowseRoot => {
            "Dieser Pfad liegt außerhalb des konfigurierten Navigationsordners."
        }
        Msg::ErrPathMissing => "Dieser Pfad existiert nicht.",
        Msg::ErrNotVideoFile => "Diese Datei ist keine Videodatei.",
        Msg::ErrNotDirectory => "Dieser Pfad ist kein Ordner.",
        Msg::ErrReadDirectory => "Der Ordner kann nicht gelesen werden: {error}",
        Msg::ErrJobEncoding => "Diese Datei wird bereits kodiert.",
        Msg::ErrJobNotEditable => "Diese Datei wird kodiert oder ist bereits fertig.",
        Msg::ErrTargetChanged => {
            "Der Ausgabe-Codec in den Einstellungen hat sich geändert. Prüfe diese Datei vor dem Kodieren erneut."
        }
        Msg::ErrJobRipping => "Diese Datei wird gerade von der Disc gelesen.",
        Msg::ErrExperimentalSource => {
            "H.266 unterstützt keine Disc-Titel, Remuxe oder diese Art von Dolby Vision. Wähle für diese Datei in den Einstellungen einen AV1-Encoder."
        }
        Msg::ErrExperimentalDisc => {
            "Disc-Titel können nur in AV1 kodiert werden. Schließe sie ab oder entferne sie, bevor du einen experimentellen Codec wählst, oder wähle zum Rippen einen AV1-Encoder."
        }
        Msg::ErrCodecChecking => {
            "Es wird noch geprüft, ob FFmpeg {codec} in {container} schreiben kann. Versuche es gleich erneut."
        }
        Msg::ErrCodecUnavailable => {
            "Das FFmpeg des Daemons kann keine funktionierende {codec}-Datei in {container} schreiben. Installiere einen passenden Build und starte den Daemon neu oder wähle ein anderes Format."
        }
        Msg::EncoderSvtAv2 => "AV2 (experimentell)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · Nur SDR. Wiedergabe eingeschränkt. Original bleibt erhalten. Benötigt einen passenden, gepatchten FFmpeg-Build."
        }
        Msg::Av2Notice => {
            "AV2 (experimentell) · MP4 · Nur SDR. Wiedergabe eingeschränkt. Original bleibt erhalten."
        }
        Msg::ErrAv2Source => "AV2 erfordert eine SDR-Datei ohne Remux oder Disc-Import.",
        Msg::ErrAv2Movie => "AV2-MP4-Prüfung fehlgeschlagen. Original bleibt erhalten.",
        Msg::EncoderVvenc => "H.266 / VVC (experimentell)",
        Msg::CfgVvcPreset => "VVC-Voreinstellung",
        Msg::CfgVvcQp => "VVC-QP",
        Msg::DescVvenc => "Viel langsamer als AV1 und nur manchmal kleiner. Löscht die Quelle nie.",
        Msg::DescVvcPreset => {
            "0 ist am schnellsten; 4 ist am langsamsten und komprimiert am besten. Standard: 2."
        }
        Msg::DescVvcQp => {
            "Feste Qualität von 0 bis 63. Niedriger bedeutet bessere Qualität und eine größere Datei. Standard: 24."
        }
        Msg::ProbeChecking => "Der Daemon prüft, was sein FFmpeg schreiben kann.",
        Msg::ProbeMissingEncoder => "Das FFmpeg des Daemons enthält diesen Encoder nicht.",
        Msg::ProbeDecodeFailed => {
            "Das FFmpeg des Daemons kann dieses Format nicht dekodieren, daher ließe sich die Ausgabe nicht prüfen."
        }
        Msg::ProbeFailed => {
            "Eine Testkodierung in diesem Container ist auf dem Daemon fehlgeschlagen."
        }
        Msg::VvcNotice => {
            "Experimentelle H.266-/VVC-Kodierung: langsam und von wenigen Playern unterstützt. Die Quelle bleibt immer erhalten."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 kann Dolby Vision nicht beibehalten. Die Ausgabe verwendet das in dieser Datei enthaltene Standardbild."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 kann Dolby Vision nicht beibehalten. Diese Datei mit Profil 5 wird auf der GPU in HDR10 umgewandelt und nicht mit VMAF geprüft."
        }
        Msg::ErrScanRunning => "Es läuft bereits ein anderer rekursiver Ordner-Scan.",
        Msg::ErrScanDiscFirst => "Scannen Sie die Disc, bevor Sie davon rippen.",
        Msg::ErrAutostartLocalOnly => {
            "Der Autostart kann nur auf dem Rechner geändert werden, der den Daemon ausführt."
        }
        Msg::ErrIo => "E/A-Fehler bei '{operation}' an '{path}': {message}",
        Msg::ErrAnalysisFailed => "Videoanalyse fehlgeschlagen: {message}",
        Msg::ErrConfigFailed => "Konfigurationsfehler: {message}",
        Msg::ErrVmafFailed => "VMAF-Berechnung fehlgeschlagen: {message}",
        Msg::ErrParseFailed => "Parserfehler in {context}: {message}",
        Msg::ErrCommandFailed => "Befehlsausführung fehlgeschlagen: {message}",
        Msg::ErrAnalysisPanicked => "Die Analyse ist bei {path} abgestürzt",
        Msg::ErrNoVideoStream => "Die Datei enthält keinen Videostream",
        Msg::ErrMissingDecoder => {
            "Dieses FFmpeg kann {codec} nicht dekodieren. Installiere ein vollständiges FFmpeg und füge die Datei erneut hinzu"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "Die Quelle hat sich seit der Analyse geändert; entfernen und erneut hinzufügen"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "Die Quelle hat sich während der Vorbereitung geändert; entfernen und erneut hinzufügen"
        }
        Msg::ErrSourceHoldFailed => "Die Quelldatei konnte nicht offen gehalten werden: {error}",
        Msg::ErrOutputIsInput => {
            "Der Ausgabepfad entspricht der Eingabedatei; Suffix und Container prüfen"
        }
        Msg::ErrOutputExists => "Die Ausgabedatei existiert bereits und wird nicht überschrieben",
        Msg::ErrOutputAppeared => {
            "Die Ausgabedatei ist während der Kodierung aufgetaucht und wird nicht überschrieben"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg endete {missing}s vor den {duration}s der Quelle und meldete dennoch Erfolg"
        }
        Msg::ErrFfmpegFailed => "FFmpeg fehlgeschlagen ({status})",
        Msg::ErrPathNotUtf8 => "Der Dateipfad ist kein gültiges UTF-8: {path}",
        Msg::ErrEncodePanicked => "Die Kodierung ist bei {path} abgestürzt",
        Msg::Browse => "Durchsuchen…",
        Msg::RemoveRipPrompt => {
            "Diesen Auftrag entfernen? Die von der Disc ausgelesene Datei wird gelöscht."
        }
        Msg::ClearFinishedRipPrompt => {
            "Abgeschlossene Aufträge entfernen? Darunter befindliche, von der Disc ausgelesene Dateien werden gelöscht."
        }
        Msg::TerminalTooSmall => {
            "Terminal zu klein. Auf mindestens {w} × {h} vergrößern. q zum Beenden drücken."
        }
        Msg::DaemonVersionMismatch => {
            "Der laufende Daemon hat Version {daemon}, diese TUI hat {tui}. Führe `av1converter --restart` aus."
        }
        Msg::DaemonUnreachable => "Der Daemon läuft, antwortet aber nicht auf {addr}.",
        Msg::DaemonUnreachableRetrying => "Daemon nicht erreichbar, neuer Versuch…",
        Msg::DaemonTokenRejected => {
            "Der Daemon hat das Zugriffstoken dieser TUI abgelehnt. Prüfe `daemon.auth_token` in config.toml."
        }
        Msg::JobRemovedByDaemon => {
            "Dieser Auftrag ist nicht mehr in der Warteschlange des Daemons."
        }
        Msg::TracksNotConfirmed => {
            "Spuränderungen noch nicht übernommen. Datei erneut öffnen und Enter drücken."
        }
        Msg::NoAudioSelected => "Keine Audiospur ausgewählt: Die Ausgabe hat keinen Ton.",
        Msg::DaemonRestartedEditDiscarded => {
            "Der Daemon wurde neu gestartet; die Spurauswahl wurde verworfen."
        }
        Msg::DaemonRequestFailed => "Der Daemon hat nicht geantwortet: {error}",
        Msg::HostSettingsReadOnly => {
            "Host-Einstellungen sind schreibgeschützt: Der Daemon sieht diese TUI als entfernten Client."
        }
        Msg::DepsTitle => "Abhängigkeiten",
        Msg::DepFfmpeg => "FFmpeg und FFprobe (8.0+)",
        Msg::DepHevc => "HEVC (H.265)-Decoder",
        Msg::DepH264 => "H.264-Decoder",
        Msg::DepVc1 => "VC-1-Decoder",
        Msg::DepSvtAv1 => "SVT-AV1-Encoder",
        Msg::DepVmaf => "VMAF-Prüfung",
        Msg::DepOpus => "Opus-Audio-Transkodierung",
        Msg::DepLibplacebo => "libplacebo (DV-Profil-5-Tonmapping)",
        Msg::DepMakemkv => "MakeMKV (Disc-Ripping)",
        Msg::DepInstalled => "Installiert",
        Msg::DepMissing => "Fehlt",
        Msg::DepCopyCommand => "Befehl kopieren",
        Msg::DepCopied => "Befehl in die Zwischenablage kopiert",
        Msg::DepNoCommand => {
            "Keine Einzeilen-Installation auf dieser Plattform — siehe Dokumentation"
        }
        Msg::Retry => "Wiederholen",
        Msg::RetryAll => "Alle wiederholen",
        Msg::RetryRefused => "Nicht wiederholbare Dateien: {n}",
        Msg::ErrJobNotEncoding => "Diese Datei wird nicht kodiert.",
        Msg::SkipFile => "Aktuelle Datei überspringen",
        Msg::SkipFilePrompt => "Kodierung von {file} stoppen? Die anderen Dateien laufen weiter.",
        Msg::CopyPath => "Ausgabepfad kopieren",
        Msg::PathCopied => "Ausgabepfad kopiert",
        Msg::FinishedWithErrors => "Mit Fehlern abgeschlossen",
        Msg::ApplyRemainingPrompt => {
            "Diese Auswahl für diese und {n} weitere Dateien verwenden und einreihen? Spuren werden nach Position zugeordnet."
        }
        Msg::ApplyRemainingDiffers => "Dateien mit anderen Spuren: {m}. Bitte zuerst prüfen.",
        Msg::ValueNone => "Keins",
        Msg::DescRateFactorAuto => {
            "Startpunkt, ab dem der automatische CRF den höchsten Wert sucht, der die VMAF-Schwelle erreicht."
        }
        Msg::ValueNotSet => "Nicht festgelegt",
        Msg::ValueUnrestricted => "Uneingeschränkt",
        Msg::ValueSystemTemp => "Temporärer Systemordner",
        Msg::ValueAllTracks => "Alle Spuren",
        Msg::DescLanguage => "Sprache der Oberfläche und der Daemon-Meldungen.",
        Msg::DescEncoder => {
            "SVT-AV1 läuft auf der CPU. Die anderen benötigen eine unterstützte GPU von NVIDIA, Intel oder AMD."
        }
        Msg::DescBorders => "Eckenform von Bereichen und Dialogen.",
        Msg::DescSvtPreset => {
            "0 ist am langsamsten und komprimiert am besten; 13 ist am schnellsten. Standard: 4."
        }
        Msg::DescNvencPreset => {
            "p1 ist am schnellsten; p7 ist am langsamsten und liefert die beste Qualität. Standard: p4."
        }
        Msg::DescQualityPreset => {
            "Höhere Qualität ergibt größere Dateien. Mit Benutzerdefiniert legen Sie jede Auflösung selbst fest."
        }
        Msg::DescVmafEnabled => {
            "Vergleicht jede Ausgabe nach dem Kodieren mit der Quelle. Nötig für automatischen CRF und das Löschen von Quellen."
        }
        Msg::DescVmafThreshold => {
            "Mindestwert von 0 bis 100, sowohl für den Durchschnitt als auch für das schlechteste geprüfte Bild. Standard: 90."
        }
        Msg::DescRateFactor => "Niedrigere Werte ergeben bessere Qualität und größere Dateien.",
        Msg::DescFilmGrain => "Stärke des nachgebildeten Filmkorns, von 0 (aus) bis 50.",
        Msg::DescOutputSuffix => "Wird an die Namen der Ausgabedateien angehängt.",
        Msg::DescOutputContainer => "Dateiformat neuer Ausgaben.",
        Msg::DescSameDirectory => {
            "Speichert jede Ausgabe neben der Quelle. Wenn aus, wird der Ausgabeordner verwendet."
        }
        Msg::DescOutputDirectory => {
            "Vorhandener Ordner für Ausgaben, die nicht neben der Quelle gespeichert werden. Disc-Rips verwenden ihn immer."
        }
        Msg::DescTrackLanguages => {
            "Durch Kommas getrennte Sprachcodes, zum Beispiel eng, ita. Passende Spuren werden ausgewählt."
        }
        Msg::DescSelectAllFallback => {
            "Passt keine Spur, werden alle ausgewählt. Wenn aus, bleiben die erste Audiospur und keine Untertitel."
        }
        Msg::DescAudioMode => {
            "Die Anfangseinstellung neuer Dateien. Sie können sie für jede Spur ändern."
        }
        Msg::DescOpusBitrate => {
            "Stereo verwendet das Doppelte dieses Werts, 5.1 das Sechsfache. Standard: 64."
        }
        Msg::DescSkipOpus => "Kopiert Opus-Spuren, statt sie erneut zu kodieren.",
        Msg::DescCrop => "Erkennt schwarze Balken und entfernt sie.",
        Msg::DescDeinterlace => {
            "Erkennt Halbbildvideo, wie auf DVDs üblich, und wandelt es in Vollbilder um."
        }
        Msg::DescDiscRipsOnly => {
            "Selbst hinzugefügte Dateien werden weder beschnitten noch deinterlaced."
        }
        Msg::DescBindAddress => {
            "Adresse, auf der der Daemon lauscht. 127.0.0.1 erlaubt nur diesen Computer."
        }
        Msg::DescPort => "Port, auf dem der Daemon lauscht. Standard: 8399.",
        Msg::DescBrowseRoot => {
            "Nur Dateien in diesem Ordner können durchsucht oder konvertiert werden. Für Netzwerkzugriff erforderlich."
        }
        Msg::DescAccessToken => {
            "Passwort, mit dem sich Clients beim Daemon anmelden. Wird automatisch erstellt. Leer lassen, um das aktuelle zu behalten."
        }
        Msg::InsecureLanWarning => {
            "Wenn aktiv und an eine Netzwerkadresse gebunden, können andere Geräte den Daemon erreichen, und das Zugriffstoken wird unverschlüsselt übertragen."
        }
        Msg::DescBehindProxy => {
            "Aktivieren, wenn ein Reverse-Proxy auf diesem Computer an den Daemon weiterleitet. Alle Clients gelten dann als entfernt, daher sind die Einstellungen unter Daemon und Disc auch hier schreibgeschützt. Zum Ausschalten den Daemon stoppen und config.toml bearbeiten."
        }
        Msg::DescMakemkvconPath => {
            "Speicherort von makemkvcon. Leer lassen, um ihn automatisch zu finden."
        }
        Msg::DescStagingDirectory => "Hier warten ausgelesene Titel auf die Kodierung.",
        Msg::EditValue => "Wert eingeben",
        Msg::InvalidNumber => "Geben Sie eine Zahl von {min} bis {max} ein",
        Msg::InvalidWholeNumber => "Geben Sie eine ganze Zahl von {min} bis {max} ein",
        Msg::NextSection => "Nächster Abschnitt",
        Msg::PreviousSection => "Vorheriger Abschnitt",
        Msg::ShowHidden => "Versteckte zeigen",
        Msg::HideHidden => "Versteckte ausblenden",
        Msg::Search => "Suchen",
        Msg::RemoveFromList => "Aus der Liste entfernen",
        Msg::WorkContinues => {
            "Die Arbeit läuft im Hintergrund weiter. av1converter zeigt sie an, av1converter --stop beendet sie."
        }
        Msg::FinishingRequests => {
            "Der Daemon übernimmt noch die letzten Änderungen. Strg+C beendet das Warten."
        }
        Msg::ExitAppAllPrompt => {
            "Ungespeicherte Einstellungen und nicht bestätigte Dateien oder Spuren gehen verloren. Trotzdem beenden?"
        }
        Msg::Help => "Hilfe",
        Msg::HelpShiftNote => "Großbuchstaben mit Umschalt eingeben.",
        Msg::FirstLast => "Erste / letzte Zeile",
        Msg::TenRows => "10 Zeilen weiter",
    }
}
