use super::icons::Icon;
use super::{common::create_menu_item, dashboard};
use crate::app::App;
use crate::i18n::{Msg, t};
use crate::queue::JobStatus;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Gauge, List, ListItem, ListState, Padding, Paragraph},
};

/// Entries in the home menu, in keyboard navigation order.
pub const MENU_ITEMS: usize = 6;

pub(super) fn home_keys(app: &App) -> Vec<(&'static str, Msg)> {
    let mut keys = vec![("↑↓", Msg::Navigate)];
    if !app.daemon_blocked() {
        keys.push(("Enter", Msg::Select));
    }
    if app.can_return_to_queue() {
        keys.push(("Esc", Msg::BackToQueue));
    }
    keys.push(("q", Msg::Quit));
    keys
}

pub fn render_home(f: &mut Frame, app: &App) {
    let lang = app.config.language;
    let labels = [
        Msg::HomeOpenFile,
        Msg::HomeOpenFolder,
        Msg::HomeOpenFolderRecursive,
        Msg::HomeRipDisc,
        Msg::Configuration,
        Msg::Quit,
    ]
    .map(|key| t(lang, key));
    let menu_width = labels
        .iter()
        .map(|label| Span::raw(*label).width())
        .max()
        .unwrap_or(0)
        + 8;
    let menu_width = u16::try_from(menu_width).unwrap_or(u16::MAX).max(32);
    let area = f
        .area()
        .inner(Margin::new(1, 0))
        .centered_horizontally(Constraint::Max(108));
    let wide = area.width >= menu_width + 44;
    let help = dashboard::footer(app, area.width, &home_keys(app));
    let footer = u16::try_from(help.len()).unwrap_or_default();
    let notices = dashboard::notice_rows(app, area.width);
    let gap = u16::from(area.height >= 22 + notices);
    let outer = area.centered_vertically(Constraint::Max(24 + notices));
    let [header, notice, body, system, shortcuts] = Layout::vertical([
        Constraint::Length(1 + gap),
        Constraint::Length(notices),
        Constraint::Min(6),
        Constraint::Length(2 + gap),
        Constraint::Length(footer),
    ])
    .areas(outer);
    f.render_widget(dashboard::heading(app, Msg::AppTitle, header.width), header);
    dashboard::notice(f, app, notice);
    let (menu, summary) = if wide {
        let [left, right] =
            Layout::horizontal([Constraint::Length(menu_width), Constraint::Fill(1)])
                .spacing(2)
                .areas(body.centered_vertically(Constraint::Max(15)));
        (left, right)
    } else {
        let [top, bottom] =
            Layout::vertical([Constraint::Length(8), Constraint::Fill(1)]).areas(body);
        (top, bottom)
    };
    render_menu(f, app, menu, labels);
    render_summary(f, app, summary);
    render_system(f, app, system);
    f.render_widget(Paragraph::new(help), shortcuts);
}

fn render_menu(f: &mut Frame, app: &App, area: Rect, labels: [&str; MENU_ITEMS]) {
    let p = app.palette;
    let spaced = area.height >= 13;
    let pad = area.height.saturating_sub(if spaced { 13 } else { 8 }) / 2;
    let block = p
        .block(true)
        .padding(Padding::new(1, 1, pad, pad))
        .title(format!(" {} ", t(app.config.language, Msg::MenuTitle)));
    let mut items = Vec::new();
    for (index, label) in labels.into_iter().enumerate() {
        if spaced && index != 0 {
            items.push(ListItem::new(""));
        }
        items.push(create_menu_item(p, label, index, app.home_index));
    }
    let index = if spaced {
        app.home_index * 2
    } else {
        app.home_index
    };
    let mut state = ListState::default().with_selected(Some(index));
    f.render_stateful_widget(List::new(items).block(block), area, &mut state);
}

fn render_summary(f: &mut Frame, app: &App, area: Rect) {
    if area.is_empty() {
        return;
    }
    let lang = app.config.language;
    let p = app.palette;
    let jobs = &app.queue.jobs;
    let mut inner = area;
    if area.height >= 5 {
        let pad = u16::from(area.height >= 10);
        let block = p
            .block(false)
            .padding(Padding::new(1, 1, pad, pad))
            .title(format!(" {} ", t(lang, Msg::ConversionQueue)));
        inner = block.inner(area);
        f.render_widget(block, area);
    }
    let mut lines = dashboard::activity(app, inner.width);
    if jobs.is_empty() && lines.is_empty() {
        let mut idle = vec![Line::styled(
            t(lang, Msg::QueueEmpty),
            Style::new().fg(p.muted),
        )];
        if inner.height >= 6 {
            let quality =
                super::config_screen::quality_preset_name(lang, app.config.quality_preset);
            let container = app
                .config
                .output
                .for_codec(app.config.encoder.codec())
                .container
                .to_uppercase();
            idle.push(Line::default());
            for (key, value) in [
                (Msg::CfgQualityPreset, quality),
                (Msg::CfgOutputContainer, &container),
            ] {
                if key == Msg::CfgQualityPreset && app.config.encoder.codec().is_experimental() {
                    continue;
                }
                idle.push(Line::from(vec![
                    Span::raw(format!("{}  ", t(lang, key))),
                    Span::styled(value.to_owned(), p.heading()),
                ]));
            }
        }
        let height = u16::try_from(idle.len()).unwrap_or_default();
        f.render_widget(
            Paragraph::new(idle).centered(),
            inner.centered_vertically(Constraint::Length(height)),
        );
        return;
    }
    if lines.len() < usize::from(inner.height) {
        let done = jobs
            .iter()
            .filter(|j| matches!(j.status, JobStatus::Done | JobStatus::DoneWithVmaf { .. }))
            .count();
        let summary = format!(
            "{}  {}   ·   {}  {done}",
            t(lang, Msg::Files),
            jobs.len(),
            t(lang, Msg::StatusDone)
        );
        lines.insert(0, Line::styled(summary, p.heading()));
    }
    if inner.height >= 6
        && let Some(percent) = dashboard::encoding_progress(app)
    {
        let [top, gauge] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
        f.render_widget(
            Gauge::default()
                .gauge_style(p.progress())
                .ratio(percent / 100.0)
                .label(format!("{}  {percent:.0}%", t(lang, Msg::Session))),
            gauge,
        );
        inner = top;
    }
    if inner.height >= 7 {
        lines.push(Line::default());
    }
    for job in jobs.iter().filter(|j| {
        !matches!(
            j.status,
            JobStatus::Encoding { .. }
                | JobStatus::Ripping { .. }
                | JobStatus::Searching { .. }
                | JobStatus::Verifying
        )
    }) {
        if lines.len() >= usize::from(inner.height) {
            break;
        }
        lines.push(dashboard::job_line(app, job, inner.width));
    }
    f.render_widget(Paragraph::new(lines), inner);
}

fn render_system(f: &mut Frame, app: &App, area: Rect) {
    let p = app.palette;
    let lang = app.config.language;
    let encoder = format!(
        "{}{}: {}",
        if app.encoder_deps {
            String::new()
        } else {
            format!("{} ", p.icon(Icon::Warning))
        },
        t(lang, Msg::EncoderLabel),
        app.config.encoder.display_name_in(lang)
    );
    let (validation, color) =
        if !app.config.quality.vmaf_enabled || !app.config.encoder.codec().can_verify() {
            (t(lang, Msg::VmafDisabled).to_owned(), p.muted)
        } else if app.deps && app.vmaf_deps {
            let threshold = app.config.quality.vmaf_threshold;
            let ok = p.icon(Icon::Success);
            let full = format!("{ok} {}{threshold})", t(lang, Msg::VmafEnabledOpen));
            let label = if Span::raw(&full).width() + Span::raw(&encoder).width() + 5
                <= usize::from(area.width)
            {
                full
            } else {
                format!("{ok} VMAF · {}: {threshold}", t(lang, Msg::ThresholdLabel))
            };
            (label, p.success)
        } else {
            (
                format!(
                    "{} {}",
                    p.icon(Icon::Warning),
                    t(lang, Msg::DepsNotAvailable)
                ),
                p.warning,
            )
        };
    let encoder = Span::styled(
        encoder,
        Style::new().fg(if app.encoder_deps { p.info } else { p.warning }),
    );
    let validation = Span::styled(validation, Style::new().fg(color));
    let lines = if encoder.width() + validation.width() + 5 <= usize::from(area.width) {
        vec![Line::from(vec![
            encoder,
            Span::styled("  │  ", Style::new().fg(p.border)),
            validation,
        ])]
    } else {
        vec![Line::from(encoder), Line::from(validation)]
    };
    f.render_widget(Paragraph::new(lines).centered(), area);
}

#[cfg(test)]
mod tests {
    use super::render_home;
    use crate::app::App;
    use ratatui::{Terminal, backend::TestBackend};

    fn rendered_at(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| render_home(f, app)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn a_message_reaches_the_home_screen() {
        let mut app = crate::app::tests::empty_app();
        assert!(!rendered_at(&app, 100, 30).contains("MakeMKV was not found"));
        app.set_message("MakeMKV was not found");
        let screen = rendered_at(&app, 100, 30);
        assert!(screen.contains("MakeMKV was not found"));
        assert!(screen.contains("AV1 Video Converter"));
    }

    #[test]
    fn a_wrapped_notice_shows_every_line() {
        let mut app = crate::app::tests::empty_app();
        app.set_message(&format!("{}LASTWORD", "word ".repeat(20)));
        assert!(rendered_at(&app, 50, 30).contains("LASTWORD"));
    }

    #[test]
    fn a_small_terminal_shows_every_menu_entry() {
        let app = crate::app::tests::empty_app();
        let screen = rendered_at(&app, 50, 20);
        for label in [
            "Open video file",
            "Open folder (recursive)",
            "Rip DVD / Blu-ray",
            "Configuration",
            "Quit",
        ] {
            assert!(screen.contains(label), "{label} missing");
        }
    }

    #[test]
    fn a_small_terminal_shows_the_whole_notice_and_the_selected_entry() {
        let mut app = crate::app::tests::empty_app();
        app.home_index = 3;
        app.set_message("MakeMKV was not found. Install it from makemkv.com, or set makemkvcon_path under [disc] in config.toml.");
        let screen = rendered_at(&app, 50, 20);
        assert!(screen.contains("config.toml."));
        assert!(screen.contains("> Rip DVD / Blu-ray"));
    }
}
