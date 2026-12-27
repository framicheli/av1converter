pub mod common;
pub mod config_screen;
mod confirm_dialog;
mod dashboard;
mod disc;
mod dv_dialog;
mod explorer;
mod file_confirm;
mod finish;
pub mod help;
pub mod home;
pub mod icons;
mod queue;
pub mod theme;
mod track_config;

use config_screen::{render_config_screen, render_deps_screen};
use confirm_dialog::render_confirm_dialog;
use disc::{render_disc_drives, render_disc_titles};
use dv_dialog::render_dv_dialog;
use explorer::render_explorer;
use file_confirm::render_file_confirm;
use finish::render_finish;
use home::render_home;
use queue::render_queue;
use track_config::render_track_config;

pub fn terminal_too_small(screen: crate::app::Screen, area: ratatui::layout::Rect) -> bool {
    let (width, height) = min_size(screen);
    area.width < width || area.height < height
}

fn min_size(screen: crate::app::Screen) -> (u16, u16) {
    match screen {
        crate::app::Screen::Home => (50, 18),
        crate::app::Screen::TrackConfig | crate::app::Screen::Configuration => (80, 24),
        crate::app::Screen::Finish => (70, 24),
        _ => (60, 21),
    }
}

/// Draw the entire frame, including margins and overlays, with one client palette.
pub fn render(f: &mut ratatui::Frame, app: &mut crate::app::App) {
    use crate::app::Screen;

    f.render_widget(ratatui::widgets::Clear, f.area());
    app.palette.paint_canvas(f);
    if terminal_too_small(app.current_screen, f.area()) {
        render_too_small(f, app);
    } else {
        match app.current_screen {
            Screen::Home => render_home(f, app),
            Screen::FileExplorer => render_explorer(f, app),
            Screen::FileConfirm => render_file_confirm(f, app),
            Screen::DiscDrives => render_disc_drives(f, app),
            Screen::DiscTitles => render_disc_titles(f, app),
            Screen::TrackConfig => render_track_config(f, app),
            Screen::Queue => render_queue(f, app),
            Screen::Finish => render_finish(f, app),
            Screen::Configuration => render_config_screen(f, app),
            Screen::Dependencies => render_deps_screen(f, app),
        }
        if app.dv_dialog.is_some() && app.current_screen == Screen::TrackConfig {
            render_dv_dialog(f, app);
        }
    }
    if app.help_open && !terminal_too_small(app.current_screen, f.area()) {
        help::render_help(f, app);
    }
    if app.confirm_dialog.is_some() {
        render_confirm_dialog(f, app);
    }
    if app.palette.icons == icons::Icons::Ascii {
        icons::use_ascii_decoration(f.buffer_mut());
    }
}

fn render_too_small(f: &mut ratatui::Frame, app: &crate::app::App) {
    use ratatui::layout::Alignment;
    use ratatui::style::Style;
    use ratatui::widgets::{Paragraph, Wrap};

    let (w, h) = min_size(app.current_screen);
    let message = crate::i18n::t(app.config.language, crate::i18n::Msg::TerminalTooSmall)
        .replace("{w}", &w.to_string())
        .replace("{h}", &h.to_string());
    let message = Paragraph::new(message)
        .alignment(Alignment::Center)
        .style(Style::default().fg(app.palette.warning))
        .wrap(Wrap { trim: true })
        .block(app.palette.block(false));
    f.render_widget(message, f.area());
}

#[cfg(test)]
mod workflow_tests;

#[cfg(test)]
mod tests {
    use super::{
        render_confirm_dialog, render_disc_drives, render_dv_dialog, render_explorer, render_queue,
        render_track_config, terminal_too_small,
    };
    use crate::analyzer::{HdrType, VideoMetadata};
    use crate::app::{ConfirmAction, Entry, MessageKind, Screen, SelectionMode};
    use crate::i18n::{Msg, t};
    use crate::queue::{EncodingJob, JobStatus};
    use ratatui::{Terminal, backend::TestBackend, layout::Rect};

    fn rendered(width: u16, height: u16, draw: impl FnOnce(&mut ratatui::Frame)) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(draw).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn every_screen_and_overlay_uses_only_the_current_palette() {
        use super::theme::{ColorDepth, Theme};
        let mut app = crate::app::tests::empty_app();
        let mut job = EncodingJob::new("film.mkv".into());
        job.status = JobStatus::AwaitingConfig;
        app.queue.jobs.push(job);
        app.set_message("Synthetic connection warning");
        app.message_kind = MessageKind::Error;
        for screen in [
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
        ] {
            app.current_screen = screen;
            app.queue.jobs[0].status = match screen {
                Screen::Queue => JobStatus::Encoding { progress: 50.0 },
                Screen::Finish => JobStatus::DoneWithVmaf { score: 93.0 },
                _ => JobStatus::AwaitingConfig,
            };
            let (width, height) = super::min_size(screen);
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            for theme in Theme::ALL {
                let p = theme.palette(ColorDepth::TrueColor);
                app.palette = p;
                let colors = [
                    p.canvas, p.panel, p.border, p.text, p.muted, p.accent, p.info, p.success,
                    p.warning, p.caution, p.danger,
                ];
                // Exercise each base screen, its modal, then the resize path.
                for layer in 0..4 {
                    app.help_open = layer == 3;
                    app.dv_dialog = (layer == 1 && screen == Screen::TrackConfig).then_some(0);
                    app.confirm_dialog = (layer == 1 && screen != Screen::TrackConfig)
                        .then_some((ConfirmAction::ExitApp, false));
                    let w = if layer == 2 { width - 1 } else { width };
                    terminal.backend_mut().resize(w, height);
                    terminal.draw(|f| super::render(f, &mut app)).unwrap();
                    let buf = terminal.backend().buffer();
                    assert_eq!(buf.area.width, w);
                    assert!(
                        buf.content().iter().any(|cell| cell.symbol() != " "),
                        "{screen:?}"
                    );
                    for cell in buf.content() {
                        assert!(
                            colors.contains(&cell.fg) && colors.contains(&cell.bg),
                            "{screen:?} {theme:?} layer {layer}: {cell:?}"
                        );
                    }
                    if layer == 0 && screen == Screen::Queue {
                        assert!(
                            buf.content()
                                .iter()
                                .any(|cell| cell.symbol() == "█" && cell.fg == p.success)
                        );
                        assert!(
                            buf.content()
                                .iter()
                                .any(|cell| cell.symbol() == "S" && cell.fg == p.danger)
                        );
                    }
                    if layer == 2 {
                        assert_eq!(buf[(0, 0)].fg, p.border);
                        assert!(
                            buf.content()
                                .iter()
                                .any(|cell| cell.fg == p.warning && cell.symbol() != " ")
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn closing_a_dialog_repaints_one_client_without_recoloring_another() {
        use super::theme::{ColorDepth, Theme};
        use ratatui::style::{Color, Modifier};
        let mut first = crate::app::tests::empty_app();
        let mut second = crate::app::tests::empty_app();
        first.navigate_to_home();
        second.navigate_to_home();
        let mut a = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut b = Terminal::new(TestBackend::new(80, 24)).unwrap();
        second.palette = Theme::Nord.palette(ColorDepth::TrueColor);
        b.draw(|f| super::render(f, &mut second)).unwrap();
        let original = b.backend().buffer().clone();
        first.confirm_dialog = Some((ConfirmAction::ExitApp, false));
        for theme in [Theme::CatppuccinMocha, Theme::CatppuccinLatte] {
            first.palette = theme.palette(ColorDepth::TrueColor);
            a.draw(|f| super::render(f, &mut first)).unwrap();
            let buf = a.backend().buffer();
            assert_eq!(buf[(0, 0)].bg, first.palette.canvas);
            assert_eq!(buf[(40, 12)].bg, first.palette.panel);
            assert!(
                buf.content()
                    .iter()
                    .any(|cell| cell.bg == first.palette.success)
            );
        }
        first.confirm_dialog = None;
        first.palette = Theme::Monochrome.palette(ColorDepth::TrueColor);
        a.draw(|f| super::render(f, &mut first)).unwrap();
        let cells = a.backend().buffer().content();
        assert!(
            cells
                .iter()
                .all(|cell| cell.fg == Color::Reset && cell.bg == Color::Reset)
        );
        assert!(
            cells
                .iter()
                .any(|cell| cell.symbol() == ">" && cell.modifier.contains(Modifier::REVERSED))
        );
        b.draw(|f| super::render(f, &mut second)).unwrap();
        assert_eq!(b.backend().buffer(), &original);
    }

    #[test]
    fn home_opens_settings_and_escape_returns_without_changes() {
        use crossterm::event::KeyCode;

        let (mut app, _sent, _events) = crate::app::tests::attached_app();
        app.navigate_to_home();
        let lang = app.config.language;
        let home = rendered(50, 18, |f| super::render_home(f, &app));
        for action in [
            Msg::HomeOpenFile,
            Msg::HomeOpenFolder,
            Msg::HomeOpenFolderRecursive,
            Msg::HomeRipDisc,
            Msg::Configuration,
            Msg::Quit,
        ] {
            assert!(home.contains(t(lang, action)), "{home}");
        }
        for _ in 0..4 {
            crate::handle_key(&mut app, KeyCode::Down);
        }
        crate::handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.current_screen, Screen::Configuration);
        let settings = rendered(80, 24, |f| super::render_config_screen(f, &mut app));
        for label in [Msg::CfgLanguage, Msg::Save, Msg::Back] {
            assert!(settings.contains(t(lang, label)), "{settings}");
        }
        crate::handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.current_screen, Screen::Home);
        assert!(app.confirm_dialog.is_none());
    }

    #[test]
    fn removing_a_rip_warns_about_deletion_and_defaults_to_no() {
        use crossterm::event::KeyCode;

        let (mut app, sent, _events) = crate::app::tests::attached_app();
        let mut job = EncodingJob::new("disc_t01.mkv".into());
        job.temporary = true;
        job.status = JobStatus::Ready;
        app.queue.jobs = vec![job];
        app.session.ids = vec![1];
        app.navigate_to_queue();
        let queue = rendered(60, 21, |f| render_queue(f, &mut app));
        assert!(queue.contains("disc_t01.mkv"));
        assert!(queue.contains(t(app.config.language, Msg::StatusReady)));

        crate::handle_key(&mut app, KeyCode::Delete);
        assert!(matches!(
            app.confirm_dialog,
            Some((ConfirmAction::RemoveRip(0), false))
        ));
        let dialog = rendered(80, 24, |f| {
            render_queue(f, &mut app);
            render_confirm_dialog(f, &app);
        });
        for label in [Msg::RemoveRipPrompt, Msg::Yes, Msg::No] {
            assert!(dialog.contains(t(app.config.language, label)), "{dialog}");
        }
        crate::handle_key(&mut app, KeyCode::Enter);
        assert!(app.confirm_dialog.is_none());
        assert_eq!(app.queue.jobs.len(), 1);
        assert!(matches!(
            sent.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ));
    }

    #[test]
    fn home_returns_to_an_active_rip_before_the_first_job_arrives() {
        let mut app = crate::app::tests::empty_app();
        let esc = crossterm::event::KeyCode::Esc;
        crate::handle_key(&mut app, esc);
        assert_eq!(app.current_screen, Screen::Home);
        assert!(!rendered(100, 30, |f| super::render_home(f, &app)).contains("Esc"));

        app.session.disc_active = true;
        assert!(rendered(100, 30, |f| super::render_home(f, &app)).contains("Esc"));
        crate::handle_key(&mut app, esc);
        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn finish_and_file_confirm_show_an_unreachable_daemon() {
        let (mut app, _sent, events) = crate::app::tests::attached_app();
        events
            .send(crate::daemon::client::ClientEvent::Unreachable(
                "refused".into(),
            ))
            .unwrap();
        app.process_client_events();
        let retrying = t(app.config.language, Msg::DaemonUnreachableRetrying);

        let finish = rendered(100, 30, |frame| super::render_finish(frame, &mut app));
        let confirm = rendered(100, 30, |frame| super::render_file_confirm(frame, &mut app));

        assert!(finish.contains(retrying));
        assert!(confirm.contains(retrying));
    }

    #[test]
    fn finish_shows_the_daemon_session_time() {
        let (mut app, _sent, events) = crate::app::tests::attached_app();
        let mut snapshot = crate::app::tests::snapshot_with(901, false, &["/n/a.mkv"]);
        snapshot.queue.state.jobs[0].status = JobStatus::Done;
        snapshot.elapsed_secs = Some(90);
        events
            .send(crate::daemon::client::ClientEvent::Snapshot(Box::new(
                snapshot,
            )))
            .unwrap();
        app.process_client_events();

        let finish = rendered(100, 30, |frame| super::render_finish(frame, &mut app));

        assert!(finish.contains("01:30"), "{finish}");
    }

    #[test]
    fn queue_offers_continue_only_when_finish_can_open() {
        let mut app = crate::app::tests::empty_app();
        app.navigate_to_queue();
        let label = t(app.config.language, Msg::Continue);
        let enter = crossterm::event::KeyCode::Enter;
        for status in [None, Some(JobStatus::Ready), Some(JobStatus::Done)] {
            let finished = matches!(status, Some(JobStatus::Done));
            if let Some(status) = status {
                let mut job = EncodingJob::new("movie.mkv".into());
                job.status = status;
                app.queue.jobs = vec![job];
            }
            let queue = rendered(120, 30, |f| super::render_queue(f, &mut app));
            assert_eq!(queue.contains(label), finished);
            crate::handle_key(&mut app, enter);
            assert_eq!(
                app.current_screen,
                if finished {
                    Screen::Finish
                } else {
                    Screen::Queue
                }
            );
        }
    }

    #[test]
    fn compact_terminals_get_the_resize_screen() {
        assert!(terminal_too_small(Screen::Home, Rect::new(0, 0, 40, 14)));
        assert!(!terminal_too_small(Screen::Home, Rect::new(0, 0, 50, 18)));
        assert!(terminal_too_small(
            Screen::TrackConfig,
            Rect::new(0, 0, 60, 21)
        ));
    }

    #[test]
    fn compact_confirmation_keeps_yes_and_no_visible() {
        let mut app = crate::app::tests::empty_app();
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));

        let screen = rendered(20, 5, |frame| render_confirm_dialog(frame, &app));

        let lang = app.config.language;
        assert!(screen.contains(&format!("y {}", t(lang, Msg::Yes))));
        assert!(screen.contains(&format!("n {}", t(lang, Msg::No))));
    }

    #[test]
    fn a_short_terminal_still_shows_the_confirmation_prompt() {
        let mut app = crate::app::tests::empty_app();
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));

        let screen = rendered(60, 16, |frame| render_confirm_dialog(frame, &app));

        assert!(screen.contains("Files or track choices you have not"));
    }

    #[test]
    fn profile_five_warning_fits_the_supported_terminal() {
        let mut app = crate::app::tests::empty_app();
        let mut job = EncodingJob::new("profile5.mkv".into());
        job.metadata = Some(VideoMetadata {
            width: 3840,
            height: 2160,
            hdr_type: HdrType::DolbyVision,
            dv_profile: Some(5),
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: "hevc".to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 60.0,
        });
        app.queue.jobs.push(job);
        app.dv_dialog = Some(1);

        let screen = rendered(80, 24, |frame| render_dv_dialog(frame, &app));

        assert!(screen.contains("Profile 5"));
        assert!(screen.contains("Use recommended"));
    }

    #[test]
    fn a_long_notice_leaves_room_for_both_track_lists() {
        let mut app = crate::app::tests::empty_app();
        let mut job = EncodingJob::new("movie.mkv".into());
        job.status = JobStatus::AwaitingConfig;
        job.audio_tracks = vec![crate::tracks::AudioTrack {
            index: 1,
            language: Some("eng".to_string()),
            codec: "dts".to_string(),
            channels: Some(6),
            channel_layout: None,
            title: None,
            bitrate: None,
            sample_rate: None,
        }];
        job.subtitle_tracks = vec![crate::tracks::SubtitleTrack {
            index: 2,
            language: Some("ita".to_string()),
            codec: "subrip".to_string(),
            title: None,
            forced: false,
            external: None,
            external_stream: 0,
        }];
        app.queue.jobs.push(job);
        app.set_message(&"a very long notice that wraps over several rows ".repeat(12));

        let screen = rendered(80, 24, |frame| render_track_config(frame, &mut app));

        assert!(screen.contains("1: eng"), "audio entry missing");
        assert!(screen.contains("2: ita"), "subtitle entry missing");
    }

    #[test]
    fn drive_discovery_errors_are_visible_on_the_drive_screen() {
        let mut app = crate::app::tests::empty_app();
        app.message = Some("drive permission denied".to_string());
        app.message_kind = MessageKind::Error;

        let screen = rendered(80, 24, |frame| render_disc_drives(frame, &mut app));

        assert!(screen.contains("drive permission denied"));
    }

    #[test]
    fn disc_images_have_a_scan_action_in_the_explorer() {
        let mut app = crate::app::tests::empty_app();
        app.selection_mode = SelectionMode::DiscFolder;
        app.dir_entries = vec![Entry {
            path: "movie.iso".into(),
            is_dir: false,
            size: Some(1),
        }];

        let screen = rendered(80, 24, |frame| render_explorer(frame, &mut app));

        assert!(screen.contains("Scan disc image"));
    }

    #[test]
    fn a_recursive_folder_choice_says_so_in_the_explorer_title() {
        let mut app = crate::app::tests::empty_app();
        app.selection_mode = SelectionMode::FolderRecursive;

        let screen = rendered(80, 24, |frame| render_explorer(frame, &mut app));

        assert!(screen.contains("Select a folder (recursive)"));
    }

    #[test]
    fn analysis_progress_excludes_pending_rips() {
        let mut app = crate::app::tests::empty_app();
        let mut ripping = EncodingJob::new("ripping.mkv".into());
        ripping.status = JobStatus::Ripping { progress: 50.0 };
        let mut analyzing = EncodingJob::new("analyzing.mkv".into());
        analyzing.status = JobStatus::Analyzing;
        let mut analyzed = EncodingJob::new("analyzed.mkv".into());
        analyzed.status = JobStatus::AwaitingConfig;
        app.queue.jobs = vec![ripping, analyzing, analyzed];
        app.session.ids = vec![1, 2, 3];
        app.session.disc_active = true;

        let screen = rendered(120, 24, |frame| render_queue(frame, &mut app));

        assert!(screen.contains("(1/3)"));
        assert!(screen.contains("Cancel Disc Operation"));
    }

    #[test]
    fn the_queue_help_offers_cancelling_the_encode_during_a_rip() {
        let mut app = crate::app::tests::empty_app();
        app.queue.jobs = vec![EncodingJob::new("a.mkv".into())];
        app.session.disc_active = true;
        app.encoding_active = true;

        let screen = rendered(160, 24, |frame| render_queue(frame, &mut app));

        assert!(screen.contains("Cancel Disc Operation"));
        assert!(screen.contains("Cancel Encoding"));
    }

    #[test]
    fn a_message_reaches_the_queue_screen() {
        let mut app = crate::app::tests::empty_app();
        app.queue.jobs = vec![EncodingJob::new("a.mkv".into())];
        app.set_timed_success("Removed 2 finished", 4);

        let screen = rendered(80, 24, |frame| render_queue(frame, &mut app));

        assert!(screen.contains("Removed 2 finished"));
        assert!(screen.contains("a.mkv"));
    }

    #[test]
    fn the_dependencies_screen_lists_status_and_command() {
        let mut app = crate::app::tests::empty_app();
        app.deps_report = vec![
            crate::utils::DependencyReport {
                key: "ffmpeg",
                installed: true,
                command: Some("brew install ffmpeg"),
            },
            crate::utils::DependencyReport {
                key: "libvmaf",
                installed: false,
                command: Some("brew install ffmpeg"),
            },
            crate::utils::DependencyReport {
                key: "makemkv",
                installed: false,
                command: None,
            },
        ];

        let screen = rendered(100, 24, |frame| super::render_deps_screen(frame, &mut app));

        let lang = app.config.language;
        assert!(screen.contains(t(lang, Msg::DepsTitle)));
        assert!(screen.contains(t(lang, Msg::DepInstalled)));
        assert!(screen.contains(t(lang, Msg::DepMissing)));
        assert!(screen.contains(t(lang, Msg::DepNoCommand)));
        assert!(screen.contains("brew install ffmpeg"));
    }
}

#[cfg(test)]
mod disc_screen_tests {
    use crate::app::{App, DiscState, Screen};
    use crate::disc::DiscTitle;
    use ratatui::{Terminal, backend::TestBackend};

    fn rendered(app: &mut App) -> String {
        let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
        terminal
            .draw(|f| super::render_disc_titles(f, app))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    fn with_titles() -> App {
        let mut app = crate::app::tests::empty_app();
        app.current_screen = Screen::DiscTitles;
        app.disc_state = DiscState::Ready;
        app.disc_titles = vec![DiscTitle {
            id: 1,
            name: "title01.mkv".to_string(),
            duration: std::time::Duration::from_hours(1),
            size_bytes: 24_100_000_000,
            chapters: 12,
            tracks: vec!["eng TrueHD 7.1".to_string()],
        }];
        app
    }

    /// Navigate, Toggle and Rip are listed only when there is a list to act on.
    #[test]
    fn the_help_line_lists_only_usable_keys() {
        let listed = rendered(&mut with_titles());
        assert!(listed.contains("Space"));
        assert!(listed.contains("Enter"));

        let mut scanning = with_titles();
        scanning.disc_state = DiscState::Scanning;
        let screen = rendered(&mut scanning);
        assert!(!screen.contains("Space"), "toggle offered while scanning");
        assert!(!screen.contains("Enter"), "rip offered while scanning");
        assert!(screen.contains("Esc"));

        let mut failed = with_titles();
        failed.disc_state = DiscState::Failed("MakeMKV was not found.".to_string());
        let screen = rendered(&mut failed);
        assert!(!screen.contains("Space"), "toggle offered after a failure");
        assert!(screen.contains("Esc"));
    }

    /// Enter with nothing marked sets a message and starts no rip.
    #[test]
    fn ripping_without_a_selection_says_so() {
        let mut app = with_titles();
        app.start_disc_rip();
        assert!(app.message.is_some());
        assert!(!app.disc_operation_active());
    }

    /// An unmarked title uses the terminal's default foreground.
    #[test]
    fn unmarked_titles_use_the_default_foreground() {
        use super::theme::{ColorDepth, Theme};
        let mut app = with_titles();
        app.palette = Theme::TerminalDefault.palette(ColorDepth::TrueColor);
        let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
        terminal
            .draw(|f| super::render_disc_titles(f, &mut app))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let row = (0..buffer.area.height)
            .find(|&y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .contains("title01.mkv")
            })
            .unwrap();
        let x = (0..buffer.area.width)
            .find(|&x| buffer[(x, row)].symbol() == "t")
            .unwrap();
        assert_eq!(buffer[(x, row)].fg, ratatui::style::Color::Reset);
    }

    /// Sizes on the title list use the same binary units as the rest of the app.
    #[test]
    fn title_sizes_use_binary_units() {
        assert!(rendered(&mut with_titles()).contains("22.44 GiB"));
    }
}
