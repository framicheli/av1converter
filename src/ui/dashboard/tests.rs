use crate::app::{App, ConfirmAction, Screen};
use crate::daemon::client::ClientEvent;
use crate::i18n::{Language, Msg, t};
use crate::queue::{EncodingJob, JobStatus};
use crate::ui::theme::{ColorDepth, Theme};
use crossterm::event::KeyCode;
use ratatui::text::Span;
use ratatui::{Terminal, backend::TestBackend};

fn working() -> App {
    let mut app = crate::app::tests::empty_app();
    app.clear_message();
    app.encoder_deps = true;
    app.deps = true;
    app.vmaf_deps = true;
    for (name, status) in [
        ("Alpine.mkv", JobStatus::DoneWithVmaf { score: 97.4 }),
        ("Blue Planet.mkv", JobStatus::Encoding { progress: 64.3 }),
        ("Crossing.mkv", JobStatus::Ready),
        ("Desert.mkv", JobStatus::Ripping { progress: 23.8 }),
    ] {
        let mut job = EncodingJob::new(name.into());
        job.status = status;
        app.queue.jobs.push(job);
    }
    app.queue.jobs[1].crf = Some(25);
    app.queue.current_job_index = 1;
    app.queue_cursor = 1;
    app.encoding_active = true;
    app.session.disc_active = true;
    app.session.ids = vec![1, 2, 3, 4];
    app.queue.total_jobs_to_encode = 3;
    app.queue.encoding_progress_done = 1;
    app.queue.converted_count = 1;
    app
}

fn draw(terminal: &mut Terminal<TestBackend>, app: &mut App) -> String {
    terminal.draw(|f| crate::ui::render(f, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buffer.area.height {
        let mut x = 0;
        while x < buffer.area.width {
            let symbol = buffer[(x, y)].symbol();
            text.push_str(symbol);
            x += u16::try_from(Span::raw(symbol).width().max(1)).unwrap();
        }
        text.push('\n');
    }
    text
}

#[test]
fn concurrent_work_and_controls_fit_dark_light_and_monochrome_dashboards() {
    let mut app = working();
    for (screen, width, height) in [
        (Screen::Home, 50, 18),
        (Screen::Home, 80, 24),
        (Screen::Home, 120, 40),
        (Screen::Queue, 60, 21),
        (Screen::Queue, 80, 24),
        (Screen::Queue, 120, 40),
    ] {
        app.current_screen = screen;
        for theme in [
            Theme::CatppuccinMocha,
            Theme::CatppuccinLatte,
            Theme::Monochrome,
        ] {
            app.palette = theme.palette(ColorDepth::TrueColor);
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            let text = draw(&mut terminal, &mut app);
            for label in [
                "Connected",
                "Encoding 64.3%  Blue Planet.mkv",
                "Ripping 23.8%  Desert.mkv",
                "q Quit",
            ] {
                assert!(
                    text.contains(label),
                    "{label}: {screen:?} {width}x{height}\n{text}"
                );
            }
            if screen == Screen::Home {
                assert!(text.contains("Esc Back to queue"));
                assert!(text.contains("threshold: 90"));
            } else {
                assert!(text.contains("Cancel Disc Operation"));
                assert!(text.contains("E Cancel Encoding"));
                assert!(text.contains("ETA  --:--"));
                assert!(text.contains("Selected file · 2 / 4"));
                assert_eq!(
                    text.lines()
                        .any(|line| line.contains("Files · 4") && line.contains("Selected file")),
                    width == 120
                );
                let selected = terminal
                    .backend()
                    .buffer()
                    .content()
                    .iter()
                    .find(|c| c.symbol() == ">")
                    .unwrap();
                if theme == Theme::Monochrome {
                    assert!(
                        selected
                            .modifier
                            .contains(ratatui::style::Modifier::REVERSED)
                    );
                } else {
                    assert_eq!(
                        (selected.fg, selected.bg),
                        (app.palette.canvas, app.palette.accent)
                    );
                }
            }
        }
    }
}

#[test]
fn filename_elision_keeps_whole_graphemes_and_the_distinguishing_suffix() {
    let name = "e\u{301}电影abcdefghijk-S02E09.mkv";
    for width in 0..26 {
        let short = super::filename(name, width);
        assert!(Span::raw(&short).width() <= width);
        assert!(!short.starts_with("e…"));
    }
    let short = super::filename(name, 19);
    assert!(short.starts_with("e\u{301}电影"));
    assert!(short.ends_with("02E09.mkv"));
    assert!(short.contains('…'));
    assert_eq!(super::filename("a\nb.mkv", 20), "a b.mkv");
}

#[test]
fn translated_controls_and_status_survive_a_long_name_at_minimum_width() {
    let mut app = working();
    app.queue.jobs[1].path = format!("{}-09.mkv", "电影e\u{301}".repeat(60)).into();
    for lang in Language::ALL {
        app.config.language = lang;
        app.saved_config.language = lang;
        for (screen, w, h) in [(Screen::Home, 50, 18), (Screen::Queue, 60, 21)] {
            app.current_screen = screen;
            let text = draw(
                &mut Terminal::new(TestBackend::new(w, h)).unwrap(),
                &mut app,
            );
            assert!(text.contains(t(lang, Msg::Quit)), "{text}");
            assert!(text.contains("09.mkv"), "{text}");
            if screen == Screen::Queue {
                for label in [
                    Msg::CancelDiscTitle,
                    Msg::CancelEncodingTitle,
                    Msg::Encoding,
                    Msg::StatusRipping,
                ] {
                    assert!(text.contains(t(lang, label)), "{label:?} {text}");
                }
            } else {
                assert!(
                    text.contains(t(lang, Msg::HomeOpenFolderRecursive)),
                    "{text}"
                );
                assert!(text.contains(t(lang, Msg::BackToQueue)), "{text}");
            }
        }
    }
}

#[test]
fn the_cursor_and_modal_survive_resizing_during_encoding() {
    let mut app = working();
    app.current_screen = Screen::Queue;
    app.queue_cursor = 2;
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    let wide = draw(&mut terminal, &mut app);
    assert!(wide.contains("Encoding 64.3%  Blue Planet.mkv"));
    assert!(wide.contains("Selected file · 3 / 4"));
    assert!(wide.contains("> ● Crossing.mkv"));
    crate::handle_key(&mut app, KeyCode::Char('E'));
    assert!(matches!(
        app.confirm_dialog,
        Some((ConfirmAction::CancelEncoding, false))
    ));
    app.queue.jobs[1].status = JobStatus::Encoding { progress: 78.5 };
    terminal.backend_mut().resize(60, 21);
    let compact = draw(&mut terminal, &mut app);
    assert!(compact.contains("Cancel Encoding"));
    crate::handle_key(&mut app, KeyCode::Esc);
    let compact = draw(&mut terminal, &mut app);
    assert!(compact.contains("Encoding 78.5%  Blue Planet.mkv"));
    assert!(compact.contains("Selected file · 3 / 4"));
    assert!(compact.contains("> ● Crossing.mkv"));
    assert_eq!(app.queue_cursor, 2);
}

#[test]
fn empty_blocked_and_unsaved_states_never_offer_invalid_actions() {
    let (mut app, _, events) = crate::app::tests::attached_app();
    app.clear_message();
    app.queue.jobs.clear();
    app.encoding_active = false;
    app.current_screen = Screen::Queue;
    let mut terminal = Terminal::new(TestBackend::new(60, 21)).unwrap();
    let empty = draw(&mut terminal, &mut app);
    assert!(empty.contains("Queue is empty"));
    assert!(!empty.contains("Enter"));
    assert!(!empty.contains("0%"));
    app.preview_appearance(|draft| draft.theme = Theme::Nord);
    events
        .send(ClientEvent::Unreachable("offline".into()))
        .unwrap();
    app.process_client_events();
    for screen in [Screen::Queue, Screen::Home] {
        app.current_screen = screen;
        let text = draw(&mut terminal, &mut app);
        assert!(text.contains("Disconnected"));
        assert!(text.contains("Unsaved changes"));
        assert!(
            text.contains(t(app.config.language, Msg::DaemonUnreachableRetrying)),
            "{text}"
        );
        assert!(!text.contains("Enter"));
        assert!(!text.contains("a Add to queue"));
    }
    app.set_message("Unreadable queue kept at /example/queue.json");
    assert!(draw(&mut terminal, &mut app).contains("/example/queue.json"));
}

#[test]
fn stage_specific_data_disappears_when_the_stage_changes() {
    let mut app = working();
    app.current_screen = Screen::Queue;
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    for (status, expected) in [
        (JobStatus::Analyzing, "Analyzing..."),
        (JobStatus::AwaitingConfig, "Enter Confirm tracks"),
        (
            JobStatus::Searching { progress: 33.0 },
            "Finding CRF... 33.0%",
        ),
        (JobStatus::Verifying, "Verifying quality..."),
        (
            JobStatus::Skipped {
                reason: "Cancelled".into(),
            },
            "Cancelled",
        ),
        (
            JobStatus::Error {
                message: "probe failure".into(),
            },
            "probe failure",
        ),
        (
            JobStatus::DoneVmafFailed {
                reason: "verification error".into(),
            },
            "Verification failed",
        ),
        (JobStatus::DoneWithVmaf { score: 96.5 }, "VMAF: 96.5"),
    ] {
        app.queue.jobs[1].status = status;
        let text = draw(&mut terminal, &mut app);
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("ETA"));
        assert!(!text.contains("64.3%"));
    }
}

#[test]
fn a_long_queue_follows_job_identity_and_resets_details_when_the_job_disappears() {
    let (mut app, sent, events) = crate::app::tests::attached_app();
    app.current_screen = Screen::Queue;
    let mut terminal = Terminal::new(TestBackend::new(60, 21)).unwrap();
    for (time, removed) in [(1000, None), (1001, Some(0)), (1002, Some(23))] {
        let mut snap = crate::app::tests::snapshot_with(time, false, &["test.mkv"; 30]);
        for (i, job) in snap.queue.state.jobs.iter_mut().enumerate() {
            job.path = format!("episode-{i}.mkv").into();
            job.status = JobStatus::Error {
                message: format!("first-{i}\n{}last-{i}", "diagnostic\n".repeat(12)),
            };
        }
        if let Some(index) = removed {
            snap.queue.state.jobs.remove(index);
            snap.queue.ids.remove(index);
        }
        events.send(ClientEvent::Snapshot(Box::new(snap))).unwrap();
        app.process_client_events();
        if removed.is_none() {
            app.queue_cursor = 23;
            app.detail_scroll = u16::MAX;
        }
        let text = draw(&mut terminal, &mut app);
        if removed == Some(23) {
            assert_eq!(app.detail_scroll, 0);
            assert!(text.contains("first-22"), "{text}");
        } else {
            assert!(text.contains("> ✗ episode-23.mkv"), "{text}");
            assert!(text.contains("last-23"), "{text}");
        }
    }
    assert!(sent.try_recv().is_err());
}
