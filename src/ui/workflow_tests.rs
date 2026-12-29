use crate::analyzer::{DvMode, HdrType, VideoMetadata};
use crate::app::{App, ConfirmAction, DiscState, Entry, Screen, SelectionMode, TrackFocus};
use crate::daemon::client::ClientEvent;
use crate::i18n::{Language, Msg, t};
use crate::queue::{EncodingJob, JobStatus};
use crate::tracks::{AudioTrack, SubtitleTrack};
use crossterm::event::KeyCode;
use ratatui::text::Span;
use ratatui::{Terminal, backend::TestBackend};

/// The screen as text, without the blank second cell of wide characters.
fn draw(app: &mut App, width: u16, height: u16) -> String {
    drawn(width, height, |f| super::render(f, app))
}

/// The open confirmation alone, without the screen behind it.
fn draw_dialog(app: &App, width: u16, height: u16) -> String {
    drawn(width, height, |f| {
        super::confirm_dialog::render_confirm_dialog(f, app);
    })
}

fn drawn(width: u16, height: u16, render: impl FnOnce(&mut ratatui::Frame)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(render).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..height {
        let mut x = 0;
        while x < width {
            let symbol = buffer[(x, y)].symbol();
            text.push_str(symbol);
            x += u16::try_from(Span::raw(symbol).width().max(1)).unwrap();
        }
        text.push('\n');
    }
    text
}

/// Whether `text` is shown in full, even when wrapped inside a panel.
fn shows(screen: &str, text: &str) -> bool {
    let squash = |s: &str| {
        s.chars()
            .filter(|c| !c.is_whitespace() && !"│─┌┐└┘╭╮╰╯".contains(*c))
            .collect::<String>()
    };
    squash(screen).contains(&squash(text))
}

#[track_caller]
fn assert_shows(app: &App, screen: &str, labels: &[Msg]) {
    let lang = app.config.language;
    for &label in labels {
        assert!(
            shows(screen, t(lang, label)),
            "{lang:?} {label:?}\n{screen}"
        );
    }
}

fn metadata(hdr_type: HdrType) -> VideoMetadata {
    VideoMetadata {
        width: 3840,
        height: 2160,
        hdr_type,
        dv_profile: (hdr_type == HdrType::DolbyVision).then_some(5),
        dv_bl_compat: None,
        hdr10_static: None,
        hdr10_plus: true,
        codec_name: "hevc".into(),
        frame_rate_num: 24,
        frame_rate_den: 1,
        duration_secs: 60.0,
    }
}

fn long_name() -> String {
    format!("{}-S02E09.mkv", "電影 Season ".repeat(20))
}

/// A Dolby Vision file with a track of each kind, and a second waiting file.
fn track_config() -> App {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    let mut job = EncodingJob::new(long_name().into());
    job.status = JobStatus::AwaitingConfig;
    job.metadata = Some(metadata(HdrType::DolbyVision));
    job.output_path = Some("film_av1.webm".into());
    job.audio_tracks = vec![AudioTrack {
        index: 1,
        language: Some("eng".into()),
        codec: "dts".into(),
        channels: Some(6),
        channel_layout: None,
        title: Some("Director commentary with the whole cast and crew".into()),
        bitrate: None,
        sample_rate: None,
    }];
    job.subtitle_tracks = vec![SubtitleTrack {
        index: 2,
        language: Some("ita".into()),
        codec: "hdmv_pgs_subtitle".into(),
        title: None,
        forced: true,
        external: None,
        external_stream: 0,
    }];
    job.track_selection.audio_indices = vec![1];
    job.track_selection.subtitle_indices = vec![2];
    let mut other = EncodingJob::new("other.mkv".into());
    other.status = JobStatus::AwaitingConfig;
    app.queue.jobs = vec![job, other];
    app.session.ids = vec![1, 2];
    app.opus_deps = false;
    app.current_screen = Screen::TrackConfig;
    app
}

#[test]
fn source_screens_keep_names_and_actions_visible_in_every_language() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_dir = format!("/{}/Season 2", "archive/".repeat(20)).into();
    app.dir_entries = vec![
        Entry {
            path: "..".into(),
            is_dir: true,
            size: None,
        },
        Entry {
            path: long_name().into(),
            is_dir: false,
            size: Some(3 << 30),
        },
    ];
    app.explorer_index = 1;
    app.explorer_list_state.select(Some(1));
    app.selected_files.push(long_name().into());
    let mut job = EncodingJob::new(long_name().into());
    job.source_size = Some(3 << 30);
    app.queue.jobs.push(job);
    for lang in Language::ALL {
        app.config.language = lang;
        for (mode, title) in [
            (SelectionMode::File, Msg::SelectVideoFile),
            (SelectionMode::Folder, Msg::SelectFolder),
            (SelectionMode::FolderRecursive, Msg::SelectFolderRecursive),
            (SelectionMode::DiscFolder, Msg::DiscSelectFolder),
        ] {
            app.current_screen = Screen::FileExplorer;
            let chooses_files = mode == SelectionMode::File;
            app.selection_mode = mode;
            let text = draw(&mut app, 60, 21);
            assert_shows(&app, &text, &[title, Msg::Back, Msg::Quit]);
            for part in ["Season 2 ", "S02E09.mkv", "3.00 GiB", "> "] {
                assert!(text.contains(part), "{lang:?} {part}\n{text}");
            }
            let count = t(lang, Msg::SelectedCount).replace("{n}", "1");
            assert_eq!(text.contains(&count), chooses_files, "{text}");
        }
        app.current_screen = Screen::FileConfirm;
        let text = draw(&mut app, 60, 21);
        assert_shows(&app, &text, &[Msg::ConfirmSelection, Msg::Proceed]);
        assert!(text.contains("S02E09.mkv"), "{text}");
        assert!(text.contains("3.00 GiB"), "{text}");
    }
}

#[test]
fn an_unreadable_folder_keeps_its_error_above_the_list() {
    let (mut app, _sent, events) = crate::app::tests::attached_app();
    app.current_screen = Screen::FileExplorer;
    app.set_message("Permission denied: /srv/private");
    let text = draw(&mut app, 60, 21);
    assert!(text.contains("Permission denied: /srv/private"));
    assert!(text.contains("Enter"));

    events
        .send(ClientEvent::Unreachable("offline".into()))
        .unwrap();
    app.process_client_events();
    let text = draw(&mut app, 60, 21);
    assert_shows(
        &app,
        &text,
        &[Msg::Disconnected, Msg::DaemonUnreachableRetrying, Msg::Back],
    );
    assert!(!text.contains("Enter"), "{text}");
    assert!(!text.contains("Space"), "{text}");
}

#[test]
fn disc_states_say_what_is_happening_and_long_track_lists_stop_at_the_end() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::DiscDrives;
    app.disc_state = DiscState::Ready;
    app.disc_drives = vec![crate::disc::DiscDrive {
        id: 0,
        name: "A drive with a very long model name BD-RE BH16NS55".into(),
        disc_label: None,
    }];
    let text = draw(&mut app, 60, 21);
    assert_shows(&app, &text, &[Msg::DiscDriveEmpty, Msg::DiscOpenFolder]);

    app.current_screen = Screen::DiscTitles;
    app.disc_titles = vec![crate::disc::DiscTitle {
        id: 1,
        name: "title01.mkv".into(),
        duration: std::time::Duration::from_hours(1),
        size_bytes: 1 << 30,
        chapters: 12,
        tracks: (0..30).map(|n| format!("track-{n}")).collect(),
    }];
    app.disc_selected = vec![1];
    app.detail_scroll = u16::MAX;
    let text = draw(&mut app, 60, 21);
    assert!(text.contains("> [x] title01.mkv"), "{text}");
    assert!(text.contains("1 selected"), "{text}");
    assert!(text.contains("track-29"), "{text}");
    assert_eq!(app.detail_scroll, 25);

    for (state, expected) in [
        (DiscState::Scanning, "◐ "),
        (DiscState::Cancelling, "◐ "),
        (
            DiscState::Failed("MakeMKV licence expired".into()),
            "✗ MakeMKV licence expired",
        ),
    ] {
        app.disc_state = state;
        let text = draw(&mut app, 60, 21);
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("title01.mkv"), "{text}");
    }
}

#[test]
fn tracks_warn_when_every_audio_track_is_off() {
    let mut app = track_config();
    for lang in Language::ALL {
        app.config.language = lang;
        app.queue.jobs[0].track_selection.audio_indices.clear();
        let text = draw(&mut app, 80, 24);
        assert_shows(
            &app,
            &text,
            &[Msg::NoAudioSelected, Msg::Hdr10PlusDroppedHint],
        );
        app.queue.jobs[0].track_selection.audio_indices = vec![1];
        let text = draw(&mut app, 80, 24);
        assert!(!shows(&text, t(lang, Msg::NoAudioSelected)), "{text}");
    }
    app.config.language = Language::English;
    let silent = t(Language::English, Msg::NoAudioSelected);

    // Nothing can be changed any more, so a warning would not help.
    app.queue.jobs[0].track_selection.audio_indices.clear();
    app.queue.jobs[0].status = JobStatus::Encoding { progress: 1.0 };
    let text = draw(&mut app, 80, 24);
    assert!(!shows(&text, silent), "{text}");

    // A source without audio has nothing to select.
    app.queue.jobs[0].status = JobStatus::AwaitingConfig;
    app.queue.jobs[0].audio_tracks.clear();
    let text = draw(&mut app, 80, 24);
    assert!(!shows(&text, silent), "{text}");
}

#[test]
fn track_warnings_and_controls_fit_the_minimum_size_in_every_language() {
    let mut app = track_config();
    app.queue.jobs[0].dv_mode = Some(DvMode::ToHdr10);
    app.queue.jobs[0].track_selection.set_audio_opus(1, true);
    app.set_message(&"a long daemon notice ".repeat(30));
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for focus in [TrackFocus::Audio, TrackFocus::Subtitle, TrackFocus::Confirm] {
            let confirm = focus == TrackFocus::Confirm;
            app.track_focus = focus;
            let text = draw(&mut app, 80, 24);
            assert_shows(
                &app,
                &text,
                &[
                    Msg::Hdr10PlusDroppedHint,
                    Msg::OpusUnavailable,
                    Msg::DvConvertedTag,
                    Msg::ApplyRemaining,
                    Msg::Help,
                    Msg::Back,
                    Msg::Quit,
                ],
            );
            for part in [
                "S02E09.mkv",
                "film_av1.webm",
                "[~] 1: eng",
                "OPUS 384k",
                "[x] 2: ita",
                "(1/2)",
            ] {
                assert!(text.contains(part), "{lang:?} {part}\n{text}");
            }
            let forced = format!("[{}]", t(lang, Msg::ForcedTag));
            assert_eq!(text.matches(&forced).count(), 1, "{text}");
            // The reason is shortened from its end, after "not included".
            let dropped: String = t(lang, Msg::SubtitleNotIncluded).chars().take(12).collect();
            assert!(shows(&text, &format!("⚠ {dropped}")), "{text}");
            let button = format!("> [ {} ]", t(lang, Msg::Continue));
            assert_eq!(text.contains(&button), confirm, "{text}");
            assert_eq!(text.matches("> [").count(), 1, "{text}");
        }
    }
}

#[test]
fn a_locked_job_says_so_and_offers_only_navigation() {
    let mut app = track_config();
    app.queue.jobs[0].status = JobStatus::Encoding { progress: 4.0 };
    let text = draw(&mut app, 80, 24);
    assert_shows(
        &app,
        &text,
        &[Msg::TracksLocked, Msg::SwitchFile, Msg::Back],
    );
    for absent in ["Space", "Enter", "Tab", "> ["] {
        assert!(!text.contains(absent), "{absent}\n{text}");
    }
}

#[test]
fn the_dolby_vision_dialog_shows_every_consequence_at_the_minimum_size() {
    let mut app = track_config();
    app.dv_dialog = Some(1);
    for lang in Language::ALL {
        app.config.language = lang;
        app.queue.jobs[0].dv_mode = None;
        let text = draw(&mut app, 80, 24);
        assert_shows(
            &app,
            &text,
            &[
                Msg::DvDialogPrompt,
                Msg::DvOptionKeep,
                Msg::DvOptionKeepDesc,
                Msg::DvOptionHdr10,
                Msg::DvOptionHdr10Desc,
                Msg::DvP5Warning,
                Msg::DvRecommended,
                Msg::UseRecommended,
            ],
        );
        assert!(text.contains("> 2. "), "{text}");
        assert!(text.contains("S02E09.mkv  [P5]"), "{text}");
        // With an earlier choice, Esc keeps it rather than the recommendation.
        app.queue.jobs[0].dv_mode = Some(DvMode::KeepDolbyVision);
        let text = draw(&mut app, 80, 24);
        assert!(!shows(&text, t(lang, Msg::UseRecommended)), "{text}");
    }
    crate::handle_key(&mut app, KeyCode::Esc);
    assert_eq!(app.queue.jobs[0].dv_mode, Some(DvMode::KeepDolbyVision));
}

#[test]
fn every_confirmation_shows_its_whole_prompt_with_no_selected() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.navigate_to_home();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for (action, title, prompt) in [
            (
                ConfirmAction::ExitApp,
                Msg::ExitAppTitle,
                Msg::ExitAppPrompt,
            ),
            (
                ConfirmAction::CancelEncoding,
                Msg::CancelEncodingTitle,
                Msg::CancelEncodingPrompt,
            ),
            (
                ConfirmAction::CancelDisc,
                Msg::CancelDiscTitle,
                Msg::CancelDiscPrompt,
            ),
            (
                ConfirmAction::CancelAnalysis,
                Msg::CancelAnalysisTitle,
                Msg::CancelAnalysisPrompt,
            ),
            (
                ConfirmAction::DiscardConfigChanges,
                Msg::DiscardConfigTitle,
                Msg::DiscardConfigPrompt,
            ),
            (
                ConfirmAction::NewConversion,
                Msg::NewConversion,
                Msg::FinishResetPrompt,
            ),
            (
                ConfirmAction::ClearFinishedRips,
                Msg::ClearFinished,
                Msg::ClearFinishedRipPrompt,
            ),
            (
                ConfirmAction::RemoveRip(0),
                Msg::RemoveFromQueue,
                Msg::RemoveRipPrompt,
            ),
        ] {
            app.confirm_dialog = Some((action, false));
            for (width, height) in [(50, 18), (40, 12), (80, 24)] {
                let text = draw(&mut app, width, height);
                assert_shows(&app, &text, &[title, prompt, Msg::Yes]);
                let no = format!("[ {} ]", t(lang, Msg::No));
                assert!(text.contains(&no), "{width}x{height}\n{text}");
            }
        }
    }
}

#[test]
fn results_never_imply_success_and_say_what_happened_to_each_source() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Finish;
    for (status, deleted) in [
        (JobStatus::DoneWithVmaf { score: 97.0 }, true),
        (
            JobStatus::QualityWarning {
                vmaf: 96.0,
                min_score: 71.5,
                threshold: 90.0,
            },
            false,
        ),
        (
            JobStatus::DoneVmafFailed {
                reason: "libvmaf crashed".into(),
            },
            false,
        ),
        (
            JobStatus::Error {
                message: format!("first line\n{}last line", "diagnostic\n".repeat(20)),
            },
            false,
        ),
    ] {
        let mut job = EncodingJob::new(long_name().into());
        job.status = status;
        job.source_deleted = deleted;
        job.source_size = Some(4 << 30);
        job.output_size = Some(1 << 30);
        app.queue.jobs.push(job);
    }
    app.queue.converted_count = 3;
    app.queue.error_count = 1;
    let jobs = app.queue.jobs.clone();
    for lang in Language::ALL {
        app.config.language = lang;
        app.queue.jobs.clone_from(&jobs);
        app.finish_cursor = 0;
        app.detail_scroll = 0;
        let text = draw(&mut app, 70, 24);
        assert!(!text.contains(t(lang, Msg::ConversionComplete)), "{text}");
        assert_shows(
            &app,
            &text,
            &[
                Msg::SourceFileDeleted,
                Msg::SourceDeletedTag,
                Msg::NewConversion,
                Msg::Quit,
            ],
        );
        assert!(text.contains("S02E09.mkv"), "{text}");
        for (cursor, labels, detail) in [
            (1, [Msg::QualityWarning, Msg::SourceKept], "71.5"),
            (
                2,
                [Msg::VerificationFailed, Msg::SourceKept],
                "libvmaf crashed",
            ),
            (3, [Msg::Error, Msg::Errors], "first line"),
        ] {
            app.finish_cursor = cursor;
            let text = draw(&mut app, 70, 24);
            assert_shows(&app, &text, &labels);
            assert!(text.contains(detail), "{text}");
        }
        app.detail_scroll = u16::MAX;
        assert!(draw(&mut app, 70, 24).contains("last line"));

        // The same outcomes for a single file.
        app.queue.jobs = vec![jobs[2].clone()];
        app.finish_cursor = 0;
        app.detail_scroll = 0;
        let text = draw(&mut app, 70, 24);
        assert_shows(&app, &text, &[Msg::VerificationFailed, Msg::SourceKept]);
        assert!(!text.contains(t(lang, Msg::ConversionComplete)), "{text}");
        assert!(
            !text.contains(&format!("✓ {}", t(lang, Msg::Success))),
            "{text}"
        );
    }
    app.config.language = Language::English;
    app.queue.jobs = vec![jobs[0].clone()];
    assert!(draw(&mut app, 70, 24).contains("✓ Conversion Complete!"));
    // Another client can add work while the results are open.
    app.queue.jobs[0].status = JobStatus::Encoding { progress: 100.0 };
    let text = draw(&mut app, 70, 24);
    assert!(!text.contains("Complete"), "{text}");
}

#[test]
fn the_autostart_hint_says_it_applies_immediately() {
    use super::config_screen::{ConfigField, visible_config_items};
    if !crate::daemon::service::supported() {
        return;
    }
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Configuration;
    app.config_selected = visible_config_items(&app.config)
        .iter()
        .position(|item| item.field == ConfigField::DaemonAutostart)
        .unwrap();
    for (lang, sentence) in [
        (Language::English, "Applies immediately, without saving."),
        (Language::Italian, "Si applica subito, senza salvare."),
        (Language::Spanish, "Se aplica al instante, sin guardar."),
        (
            Language::French,
            "S’applique immédiatement, sans enregistrer.",
        ),
        (Language::German, "Wird sofort übernommen, ohne Speichern."),
        (Language::Chinese, "立即生效，无需保存。"),
        (Language::Japanese, "保存せずにすぐ反映されます。"),
        (Language::Russian, "Действует сразу, без сохранения."),
        (
            Language::Portuguese,
            "Entra em vigor imediatamente, sem salvar.",
        ),
        (Language::Arabic, "يسري فورا دون حفظ."),
    ] {
        app.config.language = lang;
        let text = draw(&mut app, 80, 24);
        assert!(shows(&text, sentence), "{text}");
    }
}

#[test]
fn settings_name_the_section_and_keep_an_edited_value_on_screen() {
    use super::config_screen::{ConfigField, visible_config_items};
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Configuration;
    let select = |app: &mut App, field| {
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == field)
            .unwrap();
    };
    for lang in Language::ALL {
        app.config.language = lang;
        for (field, section, warning) in [
            (
                ConfigField::DeleteSource,
                Msg::GroupQuality,
                Msg::DeleteSourceWarning,
            ),
            (
                ConfigField::DaemonPort,
                Msg::GroupDaemon,
                Msg::RestartRequired,
            ),
        ] {
            select(&mut app, field);
            let text = draw(&mut app, 80, 24);
            assert_shows(&app, &text, &[warning, Msg::Save]);
            let title = format!("{} · {} ", t(lang, Msg::Settings), t(lang, section));
            assert!(text.contains(&title), "{text}");
        }
    }
    app.config.language = Language::English;
    select(&mut app, ConfigField::OutputDirectory);
    app.config_edit_buffer = Some(format!("/{}end", "nested/".repeat(30)));
    app.config_edit_cursor = 214;
    let text = draw(&mut app, 80, 24);
    assert!(text.contains("end|"), "{text}");
    assert!(!text.contains("q Quit"), "q is typed while editing\n{text}");
}

#[test]
fn the_number_editor_shows_what_is_typed() {
    use super::config_screen::{ConfigField, visible_config_items};
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Configuration;
    app.config_selected = visible_config_items(&app.config)
        .iter()
        .position(|item| item.field == ConfigField::VmafThreshold)
        .unwrap();
    for lang in Language::ALL {
        app.config.language = lang;
        let text = draw(&mut app, 80, 24);
        for (key, label) in [
            ("Tab", Msg::NextSection),
            ("←→", Msg::Adjust),
            ("Enter", Msg::EditValue),
            ("s", Msg::Save),
        ] {
            let hint = format!("{key} {}", t(lang, label));
            assert!(text.contains(&hint), "{lang:?} {hint}\n{text}");
        }
    }
    crate::handle_key(&mut app, KeyCode::Enter);
    for key in [KeyCode::Backspace, KeyCode::Backspace] {
        crate::handle_key(&mut app, key);
    }
    for character in "93.2".chars() {
        crate::handle_key(&mut app, KeyCode::Char(character));
    }
    let text = draw(&mut app, 80, 24);
    assert!(text.contains(" 93.2|"), "{text}");
}

#[test]
fn a_long_install_command_wraps_instead_of_leaving_the_screen() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Dependencies;
    let command =
        "sudo apt install ffmpeg libsvtav1enc-dev libvmaf-dev libopus-dev && echo finished";
    app.deps_report = vec![crate::utils::DependencyReport {
        key: "ffmpeg",
        installed: false,
        command: Some(command),
    }];
    let text = draw(&mut app, 60, 21);
    assert!(shows(&text, command), "{text}");
    assert!(text.contains("y Copy"), "{text}");
    app.deps_report[0].command = None;
    assert!(!draw(&mut app, 60, 21).contains("y Copy"));
}

#[test]
fn an_install_address_wider_than_the_screen_is_shown_in_full() {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Dependencies;
    let address = "https://example.org/".to_string() + &"release/".repeat(12) + "end.rpm";
    app.deps_report = vec![crate::utils::DependencyReport {
        key: "hevc",
        installed: false,
        command: Some(Box::leak(
            format!("sudo dnf install {address} && echo finished").into_boxed_str(),
        )),
    }];
    let text = draw(&mut app, 60, 21);
    let joined: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '│' && *c != '|')
        .collect();
    assert!(joined.contains(&address), "{text}");
    assert!(text.contains("&& echo finished"), "{text}");
}

#[test]
fn the_file_picker_names_what_enter_does() {
    let mut app = routes()
        .into_iter()
        .find(|app| app.current_screen == Screen::FileExplorer)
        .unwrap();
    app.selection_mode = SelectionMode::File;
    let entry = |path: &str, is_dir| Entry {
        path: path.into(),
        is_dir,
        size: None,
    };
    app.dir_entries = vec![
        entry("..", true),
        entry("/m/a", true),
        entry("/m/b.mkv", false),
    ];
    for (row, video) in [(0, false), (1, false), (2, true)] {
        app.explorer_index = row;
        let keys = super::help::screen_keys(&app);
        let enter = if video {
            Msg::Proceed
        } else {
            Msg::OpenFolderAction
        };
        assert!(keys.contains(&("Enter", enter)), "row {row}: {keys:?}");
        assert_eq!(
            keys.iter().any(|(key, _)| *key == "Space"),
            video,
            "row {row}"
        );
        assert!(keys.contains(&(".", Msg::ShowHidden)));
        assert!(keys.contains(&("/", Msg::Search)));
    }
    app.show_hidden = true;
    assert!(super::help::screen_keys(&app).contains(&(".", Msg::HideHidden)));
}

#[test]
fn the_search_text_is_shown_with_its_own_keys() {
    let mut app = routes()
        .into_iter()
        .find(|app| app.current_screen == Screen::FileExplorer)
        .unwrap();
    app.selection_mode = SelectionMode::File;
    app.selected_files.push("film.mkv".into());
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        app.explorer_search = None;
        let text = draw(&mut app, 60, 21);
        assert!(
            text.contains(&format!("/ {}", t(lang, Msg::Search))),
            "{text}"
        );
        for (typed, shown) in [
            ("two w", "/two w|".to_string()),
            (&"é".repeat(90), "éé|".into()),
        ] {
            app.explorer_search = Some((typed.to_string(), 0));
            let text = draw(&mut app, 60, 21);
            assert!(text.contains(&shown), "{text}");
            assert_shows(&app, &text, &[Msg::Confirm, Msg::Cancel]);
            assert!(
                !text.contains(&format!("? {}", t(lang, Msg::Help))),
                "{text}"
            );
            assert!(!text.contains(t(lang, Msg::Quit)), "{text}");
            app.session.reachable = false;
            let text = draw(&mut app, 60, 21);
            assert_shows(&app, &text, &[Msg::Confirm, Msg::Cancel]);
            app.session.reachable = true;
        }
    }
}

#[test]
fn an_unknown_size_is_not_shown_as_zero() {
    let mut app = crate::app::tests::empty_app();
    app.current_screen = Screen::FileConfirm;
    let sized = |size| {
        let mut job = EncodingJob::new("a.mkv".into());
        job.source_size = size;
        job
    };
    app.queue.jobs = vec![sized(Some(1 << 30)), sized(Some(1 << 30))];
    assert!(draw(&mut app, 60, 21).contains("2.00 GiB"));
    app.queue.jobs[0].source_size = None;
    let text = draw(&mut app, 60, 21);
    let title = text.lines().find(|line| line.contains("2 files selected"));
    let title = title.expect("the file count");
    assert!(!title.contains('·') && !title.contains("iB"), "{text}");
}

#[test]
fn the_exit_prompt_names_everything_that_would_be_lost() {
    let mut app = crate::app::tests::empty_app();
    app.confirm_dialog = Some((ConfirmAction::ExitApp, false));
    app.session.pending = vec![EncodingJob::new("a.mkv".into())];
    let text = draw_dialog(&app, 100, 30);
    assert_shows(&app, &text, &[Msg::ExitAppPrompt]);
    app.config.output.suffix = "_changed".into();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for (width, height) in [(40, 12), (60, 21)] {
            let text = draw(&mut app, width, height);
            assert_shows(&app, &text, &[Msg::ExitAppAllPrompt, Msg::Yes]);
        }
    }
}

/// Results of one converted, one failed and one cancelled file.
fn mixed_results() -> App {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.current_screen = Screen::Finish;
    app.queue.jobs = [
        JobStatus::Done,
        JobStatus::Error {
            message: "ffmpeg failed".into(),
        },
        JobStatus::Skipped {
            reason: "Cancelled".into(),
        },
    ]
    .into_iter()
    .map(|status| {
        let mut job = EncodingJob::new("film.mkv".into());
        job.status = status;
        let folders: Vec<_> = (10..26).map(|n| format!("{n} long folder")).collect();
        job.output_path = Some(format!("/films/{}/the end.mkv", folders.join("/")).into());
        job
    })
    .collect();
    app.session.ids = vec![1, 2, 3];
    app.queue.converted_count = 1;
    app.queue.error_count = 1;
    app.queue.skipped_count = 1;
    app.queue.cancelled_count = 1;
    app
}

#[test]
fn retry_is_offered_only_when_it_can_work() {
    let mut app = mixed_results();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for screen in [Screen::Queue, Screen::Finish] {
            app.current_screen = screen;
            let (width, height) = super::min_size(screen);
            for (row, offered) in [(0, false), (1, true), (2, true)] {
                app.queue_cursor = row;
                app.finish_cursor = row;
                let text = draw(&mut app, width, height);
                let one = format!("r {}", t(lang, Msg::Retry));
                assert_eq!(text.contains(&one), offered, "{lang:?} {row}\n{text}");
                let all = format!("R {}", t(lang, Msg::RetryAll));
                assert!(text.contains(&all), "{lang:?}\n{text}");
            }
            app.queue.jobs[1].source_deleted = true;
            app.queue_cursor = 1;
            app.finish_cursor = 1;
            let keys = super::help::screen_keys(&app);
            app.queue.jobs[1].source_deleted = false;
            assert!(!keys.iter().any(|(key, _)| matches!(*key, "r" | "R")));
        }
    }
}

#[test]
fn results_show_the_whole_output_path() {
    let mut app = mixed_results();
    let path = app.queue.jobs[0].output_path.clone().unwrap();
    let path = path.to_str().unwrap();
    assert!(path.len() > 200);
    for status in [
        JobStatus::Done,
        JobStatus::DoneWithVmaf { score: 97.0 },
        JobStatus::DoneVmafFailed {
            reason: "libvmaf crashed".into(),
        },
        JobStatus::QualityWarning {
            vmaf: 96.0,
            min_score: 71.5,
            threshold: 90.0,
        },
    ] {
        app.queue.jobs[0].status = status;
        let mut unread: Vec<&str> = path.split(' ').collect();
        for scroll in 0..20 {
            app.detail_scroll = scroll;
            let text = draw(&mut app, 70, 24);
            assert_shows(&app, &text, &[Msg::CopyPath]);
            unread.retain(|part| !text.contains(part));
        }
        assert!(unread.is_empty(), "{unread:?}");
    }
}

#[test]
fn results_without_an_output_offer_no_path() {
    let mut app = mixed_results();
    for row in [1, 2] {
        app.finish_cursor = row;
        let text = draw(&mut app, 70, 50);
        assert!(!text.contains("the end"), "{text}");
        assert!(!text.contains(t(app.config.language, Msg::CopyPath)));
        crate::handle_key(&mut app, KeyCode::Char('y'));
        assert_eq!(app.message, None);
    }
}

/// Tests have no clipboard, so the path is shown instead.
#[test]
fn y_copies_or_shows_the_output_path() {
    let mut app = mixed_results();
    crate::handle_key(&mut app, KeyCode::Char('y'));
    let path = app.queue.jobs[0].output_path.as_ref().unwrap();
    assert_eq!(app.message.as_deref(), path.to_str());
}

#[test]
fn mixed_results_are_not_headed_only_errors() {
    let mut app = mixed_results();
    for lang in Language::ALL {
        app.config.language = lang;
        let mixed = format!("✗ {}", t(lang, Msg::FinishedWithErrors));
        app.queue.converted_count = 1;
        assert!(draw(&mut app, 70, 24).contains(&mixed), "{lang:?}");
        app.queue.converted_count = 0;
        let text = draw(&mut app, 70, 24);
        assert!(!text.contains(&mixed), "{text}");
        assert!(text.contains(&format!("✗ {}", t(lang, Msg::Errors))));
    }
}

#[test]
fn the_skip_dialog_shortens_a_long_name() {
    let mut app = mixed_results();
    app.current_screen = Screen::Queue;
    app.encoding_active = true;
    app.queue.current_job_index = 0;
    app.queue.jobs[0].status = JobStatus::Encoding { progress: 5.0 };
    app.queue.jobs[0].path = format!("/films/{}-S02E09.mkv", "x".repeat(200)).into();
    app.confirm_dialog = Some((ConfirmAction::SkipFile(1), false));
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        let text = draw_dialog(&app, 60, 21);
        assert_shows(&app, &text, &[Msg::SkipFile, Msg::Yes]);
        for part in t(lang, Msg::SkipFilePrompt).split("{file}") {
            assert!(shows(&text, part), "{lang:?} {part}\n{text}");
        }
        assert!(!text.contains("{file}"), "{text}");
        assert!(text.contains("-S02E09.mkv"), "{text}");
        let no = format!("[ {} ]", t(lang, Msg::No));
        assert!(text.contains(&no), "{text}");
    }
}

#[test]
fn the_apply_prompt_fits_the_minimum_size() {
    let mut app = track_config();
    app.confirm_dialog = Some((ConfirmAction::ApplyToRemaining(1), false));
    let original = app.queue.jobs.clone();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        let differs = |n: usize| t(lang, Msg::ApplyRemainingDiffers).replace("{m}", &n.to_string());
        let prompt = |n: usize| t(lang, Msg::ApplyRemainingPrompt).replace("{n}", &n.to_string());
        // The other file has no tracks.
        app.queue.jobs.clone_from(&original);
        let text = draw_dialog(&app, 80, 24);
        assert_shows(&app, &text, &[Msg::ApplyRemaining, Msg::Yes]);
        assert!(shows(&text, &prompt(1)), "{text}");
        assert!(shows(&text, &differs(1)), "{text}");
        let no = format!("[ {} ]", t(lang, Msg::No));
        assert!(text.contains(&no), "{text}");

        app.queue.jobs[1] = original[0].clone();
        app.queue.jobs.push(original[0].clone());
        let text = draw_dialog(&app, 80, 24);
        assert!(shows(&text, &prompt(2)), "{text}");
        assert!(!shows(&text, &differs(0)), "{text}");
    }
}

/// Walks every screen from the file explorer to the results with keys only.
#[test]
fn escape_steps_back_at_every_stage_without_changing_the_queue() {
    let (mut app, sent, _events) = crate::app::tests::attached_app();
    app.clear_message();
    app.queue.jobs.clear();
    app.session.ids.clear();
    app.encoding_active = false;
    app.navigate_to_home();

    crate::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.current_screen, Screen::FileExplorer);
    app.dir_entries = vec![
        Entry {
            path: "/v/a.mkv".into(),
            is_dir: false,
            size: Some(1),
        },
        Entry {
            path: "/v/b.mkv".into(),
            is_dir: false,
            size: Some(1),
        },
    ];
    for key in [KeyCode::Char(' '), KeyCode::Down, KeyCode::Char(' ')] {
        crate::handle_key(&mut app, key);
    }
    assert!(draw(&mut app, 60, 21).contains("2 selected"));
    crate::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.current_screen, Screen::FileConfirm);
    assert!(draw(&mut app, 60, 21).contains("2 files selected"));
    crate::handle_key(&mut app, KeyCode::Esc);
    assert_ne!(app.current_screen, Screen::FileConfirm);
    assert!(app.queue.jobs.is_empty());

    let mut ready = track_config();
    app.queue.jobs = std::mem::take(&mut ready.queue.jobs);
    app.session.ids = vec![1, 2];
    app.navigate_to_queue();
    crate::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.current_screen, Screen::TrackConfig);
    app.dv_dialog = Some(1);
    crate::handle_key(&mut app, KeyCode::Esc);
    assert_eq!(app.dv_dialog, None);
    assert_eq!(app.current_screen, Screen::TrackConfig);
    crate::handle_key(&mut app, KeyCode::Esc);
    assert_eq!(app.current_screen, Screen::Queue);
    assert!(matches!(
        app.queue.jobs[0].status,
        JobStatus::AwaitingConfig
    ));

    for job in &mut app.queue.jobs {
        job.status = JobStatus::Done;
    }
    while sent.try_recv().is_ok() {}
    crate::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.current_screen, Screen::Finish);
    crate::handle_key(&mut app, KeyCode::Enter);
    assert!(draw(&mut app, 70, 24).contains("[ No ]"));
    crate::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.current_screen, Screen::Finish);
    crate::handle_key(&mut app, KeyCode::Esc);
    assert_eq!(app.current_screen, Screen::Queue);
    assert_eq!(app.queue.jobs.len(), 2);
    assert!(sent.try_recv().is_err(), "going back must not send work");
}

/// `routes`, each with every kind of work running so all its keys apply.
fn busy_routes() -> Vec<App> {
    let mut routes = routes();
    for app in &mut routes {
        app.session.reachable = true;
        app.encoding_active = true;
        app.session.disc_active = true;
        let mut analyzing = EncodingJob::new("third.mkv".into());
        analyzing.status = JobStatus::Analyzing;
        app.queue.jobs.push(analyzing);
        app.session.ids = vec![1, 2, 3];
    }
    routes
}

#[test]
fn help_lists_every_key_the_screen_accepts() {
    for mut app in busy_routes() {
        let screen = app.current_screen;
        let (width, height) = super::min_size(screen);
        for lang in Language::ALL {
            app.config.language = lang;
            app.saved_config.language = lang;
            let keys = super::help::screen_keys(&app);
            assert!(keys.len() > 1, "{screen:?}");
            app.help_open = true;
            let text = draw(&mut app, width, height);
            app.help_open = false;
            for (key, label) in keys {
                let row = text.lines().any(|line| {
                    line.contains(&format!(" {key} ")) && line.contains(t(lang, label))
                });
                assert!(row, "{screen:?} {lang:?} {key} {label:?}\n{text}");
            }
        }
    }
}

#[test]
fn help_lists_shift_tab_wherever_tab_works() {
    for mut app in busy_routes() {
        let screen = app.current_screen;
        let back = match screen {
            Screen::Configuration => Some(Msg::PreviousSection),
            Screen::TrackConfig => Some(Msg::SwitchPanel),
            _ => None,
        };
        for reachable in [true, false] {
            app.session.reachable = reachable;
            let keys = super::help::screen_keys(&app);
            let listed = keys.iter().find(|(key, _)| *key == "Shift+Tab");
            assert_eq!(listed.map(|(_, label)| *label), back, "{screen:?}");
        }
    }
}

#[test]
fn every_footer_offers_help() {
    for mut app in busy_routes() {
        let screen = app.current_screen;
        let (width, height) = super::min_size(screen);
        for lang in Language::ALL {
            app.config.language = lang;
            app.saved_config.language = lang;
            let help = format!("? {}", t(lang, Msg::Help));
            for reachable in [true, false] {
                app.session.reachable = reachable;
                let text = draw(&mut app, width, height);
                assert!(text.contains(&help), "{screen:?} {lang:?}\n{text}");
            }
            app.session.reachable = true;
            if screen == Screen::Configuration {
                app.config_edit_buffer = Some("text".into());
                let text = draw(&mut app, width, height);
                assert!(!text.contains(&help), "{text}");
                app.config_edit_buffer = None;
            }
        }
    }
}

#[test]
fn the_tracks_footer_fits_two_rows_and_help_has_the_rest() {
    let mut app = track_config();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for focus in [TrackFocus::Audio, TrackFocus::Subtitle, TrackFocus::Confirm] {
            app.track_focus = focus;
            let text = draw(&mut app, 80, 24);
            // The frame keeps one blank row below the footer.
            let above = text.lines().nth(20).unwrap();
            assert!(!above.contains(t(lang, Msg::SwitchPanel)), "{text}");
            assert_shows(&app, &text, &[Msg::ApplyRemaining, Msg::Help, Msg::Quit]);
        }
        app.track_focus = TrackFocus::Audio;
        app.help_open = true;
        let text = draw(&mut app, 80, 24);
        app.help_open = false;
        let moved = [
            Msg::SwitchMode,
            Msg::AllAudio,
            Msg::AllSubs,
            Msg::ToOpus,
            Msg::AllOpus,
            Msg::DvModeHelp,
            Msg::HelpShiftNote,
        ];
        assert_shows(&app, &text, &moved);
    }
}

#[test]
fn the_queue_lists_a_cancel_key_for_all_active_work() {
    let mut app = busy_routes()
        .into_iter()
        .find(|app| app.current_screen == Screen::Queue)
        .unwrap();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        let text = draw(&mut app, 60, 21);
        for (key, label) in [
            ("D", Msg::CancelDiscTitle),
            ("A", Msg::CancelAnalysisTitle),
            ("E", Msg::CancelEncodingTitle),
            ("S", Msg::SkipFile),
            ("Esc", Msg::Back),
        ] {
            let hint = format!("{key} {}", t(lang, label));
            assert!(text.contains(&hint), "{lang:?} {hint}\n{text}");
        }
    }
}

/// Every route with representative rows, for comparing icon and border sets.
fn routes() -> Vec<App> {
    [
        Screen::Home,
        Screen::FileExplorer,
        Screen::FileConfirm,
        Screen::DiscDrives,
        Screen::DiscTitles,
        Screen::TrackConfig,
        Screen::Queue,
        Screen::Finish,
        Screen::Configuration,
        Screen::Dependencies,
    ]
    .into_iter()
    .map(|screen| {
        let mut app = track_config();
        app.queue.jobs[0].path =
            "Season 2/a-very-long-film-name-that-is-shortened-S02E09.mkv".into();
        app.queue.jobs[1].status = JobStatus::Verifying;
        app.dir_entries = vec![Entry {
            path: "film.mkv".into(),
            is_dir: false,
            size: Some(1),
        }];
        app.disc_state = if screen == Screen::DiscTitles {
            DiscState::Scanning
        } else {
            DiscState::Ready
        };
        app.deps_report = vec![crate::utils::DependencyReport {
            key: "ffmpeg",
            installed: false,
            command: None,
        }];
        app.current_screen = screen;
        app
    })
    .collect()
}

#[test]
fn icon_and_border_choices_never_move_or_clip_the_layout() {
    use super::icons::{Borders, Icons};
    let letters = |text: &str| {
        text.chars()
            .map(|c| if c.is_alphanumeric() { c } else { ' ' })
            .collect::<String>()
    };
    for mut app in routes() {
        let screen = app.current_screen;
        let (width, height) = super::min_size(screen);
        for confirm in [false, true] {
            app.confirm_dialog = confirm.then_some((ConfirmAction::ExitApp, false));
            app.palette.icons = Icons::Unicode;
            let rounded = draw(&mut app, width, height);
            for corner in ["╭", "╮", "╰", "╯"] {
                assert!(rounded.contains(corner), "{screen:?} {corner}\n{rounded}");
            }
            app.palette.borders = Borders::Plain;
            let plain = draw(&mut app, width, height);
            app.palette.borders = Borders::Rounded;
            let straight = rounded
                .replace('╭', "┌")
                .replace('╮', "┐")
                .replace('╰', "└")
                .replace('╯', "┘");
            assert_eq!(plain, straight, "{screen:?}");

            app.palette.icons = Icons::Ascii;
            let ascii = draw(&mut app, width, height);
            assert!(ascii.is_ascii(), "{screen:?}\n{ascii}");
            app.palette.icons = Icons::NerdFont;
            let nerd = draw(&mut app, width, height);
            // ASCII spells three icons and the down arrow with letters.
            let same = letters(&rounded)
                .chars()
                .zip(letters(&ascii).chars())
                .all(|(a, b)| a == b || (a == ' ' && matches!(b, 'x' | 'o' | 'v')));
            assert_eq!(rounded.chars().count(), ascii.chars().count());
            assert!(same, "{screen:?}\n{rounded}\n{ascii}");
            assert_eq!(letters(&rounded), letters(&nerd), "{screen:?}");
        }
    }
}

#[test]
fn only_work_without_a_percentage_moves() {
    use std::time::Duration;
    let mut app = track_config();
    app.current_screen = Screen::Queue;
    let at = |app: &mut App, ms| {
        app.animate(Duration::from_millis(ms));
        draw(app, 60, 21)
    };
    for (status, moves) in [
        (JobStatus::Analyzing, true),
        (JobStatus::Verifying, true),
        (JobStatus::Encoding { progress: 40.0 }, false),
        (JobStatus::Searching { progress: 40.0 }, false),
        (JobStatus::Ripping { progress: 40.0 }, false),
        (JobStatus::Ready, false),
        (JobStatus::Done, false),
    ] {
        app.queue.jobs[0].status = status.clone();
        app.preview_appearance(|draft| draft.motion = true);
        let first = at(&mut app, 0);
        let later = at(&mut app, 250);
        assert_eq!(first != later, moves, "{status:?}\n{first}\n{later}");
        app.preview_appearance(|draft| draft.motion = false);
        assert_eq!(at(&mut app, 0), at(&mut app, 250), "{status:?}");
    }
}

#[test]
fn av2_experimental_movie_workflow() {
    use crate::config::{Encoder, VideoCodec};
    use crate::daemon::client::ClientRequest;
    let (mut app, sent, events) = crate::app::tests::attached_app();
    app.config.language = Language::English;
    app.saved_config.encoder = Encoder::SvtAv2;
    let mut snapshot = crate::app::tests::snapshot_with(930, false, &["/n/film.mkv"]);
    snapshot.live_codec = VideoCodec::Av2;
    let job = &mut snapshot.queue.state.jobs[0];
    job.status = JobStatus::AwaitingConfig;
    job.target = None;
    job.metadata = Some(VideoMetadata {
        width: 1920,
        height: 1080,
        hdr_type: HdrType::Sdr,
        dv_profile: None,
        dv_bl_compat: None,
        hdr10_static: None,
        hdr10_plus: false,
        codec_name: "h264".into(),
        frame_rate_num: 24,
        frame_rate_den: 1,
        duration_secs: 60.0,
    });
    job.generate_output_path(&crate::config::OutputConfig::default(), VideoCodec::Av2);
    events
        .send(ClientEvent::Snapshot(Box::new(snapshot)))
        .unwrap();
    app.process_client_events();
    app.navigate_to_track_config(0);
    for lang in [Language::English, Language::Italian] {
        app.config.language = lang;
        let screen = draw(&mut app, 80, 24);
        assert_shows(&app, &screen, &[Msg::Av2Notice]);
        assert!(screen.contains("film_av2.mp4"), "{screen}");
    }
    app.config.language = Language::English;
    while sent.try_recv().is_ok() {}
    crate::handle_key(&mut app, KeyCode::Enter);
    if app.confirm_dialog.is_some() {
        crate::handle_key(&mut app, KeyCode::Char('y'));
    }
    let body = sent
        .try_iter()
        .find_map(|r| {
            if let ClientRequest::SetTracks(body) = r {
                Some(body)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(body["target"], "av2");
    assert_eq!(body["remux_only"], false);
    let mut snapshot = crate::app::tests::snapshot_with(931, false, &["/n/film.mkv"]);
    let job = &mut snapshot.queue.state.jobs[0];
    job.target = Some(VideoCodec::Av2);
    job.status = JobStatus::Done;
    job.crf = Some(120);
    events
        .send(ClientEvent::Snapshot(Box::new(snapshot)))
        .unwrap();
    app.process_client_events();
    app.navigate_to_queue();
    assert!(draw(&mut app, 120, 40).contains("AV2 (Experimental)"));
    app.navigate_to_finish();
    let screen = draw(&mut app, 120, 40);
    assert!(screen.contains("AV2 (Experimental)"), "{screen}");
}

#[test]
fn av2_verification_outcomes_say_the_source_is_kept_in_every_language() {
    let (mut app, _sent, events) = crate::app::tests::attached_app();
    for (taken_ms, status, label) in [
        (930, JobStatus::Done, None),
        (931, JobStatus::DoneWithVmaf { score: 95.0 }, None),
        (
            932,
            JobStatus::QualityWarning {
                vmaf: 95.0,
                min_score: 80.0,
                threshold: 90.0,
            },
            Some("min 80.0"),
        ),
        (
            933,
            JobStatus::DoneVmafFailed {
                reason: "decoder crashed".into(),
            },
            Some("decoder crashed"),
        ),
    ] {
        let mut snapshot = crate::app::tests::snapshot_with(taken_ms, false, &["/n/film.mkv"]);
        let job = &mut snapshot.queue.state.jobs[0];
        job.target = Some(crate::config::VideoCodec::Av2);
        job.status = status.clone();
        events
            .send(ClientEvent::Snapshot(Box::new(snapshot)))
            .unwrap();
        app.process_client_events();
        app.navigate_to_finish();
        for lang in Language::ALL {
            app.config.language = lang;
            let screen = draw(&mut app, 120, 40);
            assert_shows(&app, &screen, &[Msg::SourceKept]);
            assert!(
                label.is_none_or(|label| shows(&screen, label)),
                "{lang:?} {status:?}\n{screen}"
            );
        }
    }
}

/// Confirming, encoding and finishing an H.266 job in an attached session,
/// with the settings switched back to AV1 while it runs.
#[test]
#[allow(clippy::too_many_lines)]
fn vvc_attached_workflow_keeps_the_job_target() {
    use crate::config::{Encoder, VideoCodec};
    use crate::daemon::client::ClientRequest;
    let (mut app, sent, events) = crate::app::tests::attached_app();
    app.config.language = Language::English;
    let feed = |app: &mut App, taken_ms, status: JobStatus, target, live| {
        let mut snapshot =
            crate::app::tests::snapshot_with(taken_ms, false, &["/n/film.mkv", "/n/other.mkv"]);
        snapshot.live_codec = live;
        for job in &mut snapshot.queue.state.jobs {
            job.status = JobStatus::AwaitingConfig;
            job.target = None;
            job.metadata = Some(VideoMetadata {
                width: 1920,
                height: 1080,
                hdr_type: HdrType::Sdr,
                dv_profile: None,
                dv_bl_compat: None,
                hdr10_static: None,
                hdr10_plus: false,
                codec_name: "h264".into(),
                frame_rate_num: 24,
                frame_rate_den: 1,
                duration_secs: 60.0,
            });
            job.generate_output_path(&crate::config::OutputConfig::default(), live);
        }
        if status.is_terminal() {
            snapshot.queue.state.jobs[1].status = JobStatus::Done;
        }
        let job = &mut snapshot.queue.state.jobs[0];
        job.status = status;
        job.target = target;
        if target.is_some() {
            job.crf = Some(31);
            job.output_path = Some("/n/film_vvc.mkv".into());
        }
        events
            .send(ClientEvent::Snapshot(Box::new(snapshot)))
            .unwrap();
        app.process_client_events();
    };
    let vvc = VideoCodec::Vvc;
    app.saved_config.encoder = Encoder::Vvenc;
    feed(&mut app, 900, JobStatus::AwaitingConfig, None, vvc);
    app.navigate_to_track_config(0);
    let screen = draw(&mut app, 100, 30);
    assert_shows(&app, &screen, &[Msg::VvcNotice]);
    assert!(screen.contains("film_vvc.mkv"), "{screen}");
    for lang in Language::ALL {
        app.config.language = lang;
        for dv_profile in [None, Some(7)] {
            let source = app.queue.jobs[0].metadata.as_mut().unwrap();
            source.dv_profile = dv_profile;
            source.hdr_type = if dv_profile.is_some() {
                HdrType::DolbyVision
            } else {
                HdrType::Sdr
            };
            let screen = draw(&mut app, 80, 24);
            assert_shows(&app, &screen, &[Msg::VvcNotice, Msg::Continue]);
            let refused = shows(&screen, t(lang, Msg::ErrExperimentalSource));
            assert_eq!(refused, dv_profile.is_some(), "{lang:?}\n{screen}");
        }
    }
    let source = app.queue.jobs[0].metadata.as_mut().unwrap();
    (source.hdr_type, source.dv_profile) = (HdrType::Sdr, None);
    app.config.language = Language::English;
    let keys = super::track_config::track_keys(&app);
    for (key, _) in &keys {
        assert!(!["r", "A", "d"].contains(key), "{keys:?}");
    }
    for key in ['r', 'A', 'd'] {
        crate::handle_key(&mut app, KeyCode::Char(key));
        assert!(!app.queue.jobs[0].remux_only);
        assert!(app.confirm_dialog.is_none() && app.dv_dialog.is_none());
    }
    while sent.try_recv().is_ok() {}
    crate::handle_key(&mut app, KeyCode::Enter);
    if app.confirm_dialog.is_some() {
        crate::handle_key(&mut app, KeyCode::Char('y'));
    }
    let body = sent
        .try_iter()
        .find_map(|request| match request {
            ClientRequest::SetTracks(body) => Some(body),
            _ => None,
        })
        .expect("the confirmation is sent");
    assert_eq!(body["target"], "vvc");
    assert_eq!(body["remux_only"], false);
    assert_eq!(body["apply_to_remaining"], false);

    app.saved_config.encoder = Encoder::SvtAv1;
    let encoding = JobStatus::Encoding { progress: 10.0 };
    feed(&mut app, 901, encoding, Some(vvc), VideoCodec::Av1);
    app.navigate_to_queue();
    app.queue_cursor = 0;
    let screen = draw(&mut app, 120, 40);
    assert!(screen.contains("H.266 / VVC  ·  QP 31"), "{screen}");

    let done = JobStatus::DoneWithVmaf { score: 97.0 };
    feed(&mut app, 902, done, Some(vvc), VideoCodec::Av1);
    app.navigate_to_finish();
    let screen = draw(&mut app, 120, 40);
    assert!(screen.contains("QP: 31"), "{screen}");
    assert!(!screen.contains("CRF: 31"), "{screen}");
    assert_shows(&app, &screen, &[Msg::SourceKept]);
}

/// What an H.266 encode loses of each kind of HDR is on the confirmation
/// screen, whatever was chosen for the file under AV1.
#[test]
#[allow(clippy::too_many_lines)]
fn vvc_confirmation_names_what_hdr_loses() {
    use crate::analyzer::DvMode;
    use crate::config::{Encoder, VideoCodec};
    use crate::daemon::client::ClientRequest;
    let (dropped, tone_mapped) = (Msg::VvcDolbyVisionDropped, Msg::VvcDolbyVisionToneMapped);
    let plus = Msg::Hdr10PlusDroppedHint;
    for (profile, compat, hdr10_plus, shown, tag) in [
        (None, None, false, vec![], "HDR10"),
        (None, None, true, vec![plus], "HDR10+"),
        (
            Some(8),
            Some(1),
            true,
            vec![dropped, plus],
            "Dolby Vision P8 + HDR10+ (to HDR10)",
        ),
        (
            Some(8),
            Some(4),
            false,
            vec![dropped],
            "Dolby Vision P8 (→ HLG)",
        ),
        (
            Some(5),
            Some(0),
            false,
            vec![tone_mapped],
            "Dolby Vision P5 (to HDR10)",
        ),
    ] {
        let (mut app, sent, events) = crate::app::tests::attached_app();
        app.saved_config.encoder = Encoder::Vvenc;
        let mut snapshot = crate::app::tests::snapshot_with(900, false, &["/n/film.mkv"]);
        snapshot.live_codec = VideoCodec::Vvc;
        let job = &mut snapshot.queue.state.jobs[0];
        job.status = JobStatus::AwaitingConfig;
        job.target = None;
        job.dv_mode = profile.map(|_| DvMode::KeepDolbyVision);
        job.metadata = Some(VideoMetadata {
            width: 3840,
            height: 2160,
            hdr_type: if profile.is_some() {
                HdrType::DolbyVision
            } else {
                HdrType::Pq
            },
            dv_profile: profile,
            dv_bl_compat: compat,
            hdr10_static: None,
            hdr10_plus,
            codec_name: "hevc".into(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 60.0,
        });
        let event = ClientEvent::Snapshot(Box::new(snapshot));
        events.send(event).unwrap();
        app.process_client_events();
        app.navigate_to_track_config(0);
        assert_eq!(app.dv_dialog, None, "{tag}");

        for lang in Language::ALL {
            app.config.language = lang;
            let screen = draw(&mut app, 80, 24);
            assert_shows(&app, &screen, &[Msg::VvcNotice, Msg::Continue]);
            for msg in [dropped, tone_mapped, plus] {
                let expected = shown.contains(&msg);
                assert_eq!(
                    shows(&screen, t(lang, msg)),
                    expected,
                    "{lang:?} {msg:?}\n{screen}"
                );
            }
            assert!(!shows(&screen, t(lang, Msg::ErrExperimentalSource)));
        }
        app.config.language = Language::English;
        let screen = draw(&mut app, 80, 24);
        assert!(screen.contains(tag), "{tag}\n{screen}");
        let keys = super::track_config::track_keys(&app);
        assert!(keys.iter().all(|(key, _)| *key != "d"), "{keys:?}");

        while sent.try_recv().is_ok() {}
        crate::handle_key(&mut app, KeyCode::Enter);
        if app.confirm_dialog.is_some() {
            crate::handle_key(&mut app, KeyCode::Char('y'));
        }
        let body = sent
            .try_iter()
            .find_map(|request| match request {
                ClientRequest::SetTracks(body) => Some(body),
                _ => None,
            })
            .expect("the confirmation is sent");
        let mode = profile.map(|_| crate::daemon::api::dv_mode_name(DvMode::ToHdr10));
        assert_eq!(body["dv_mode"], serde_json::json!(mode), "{tag}");
    }
}
