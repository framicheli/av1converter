//! The `?` overlay: every key the current screen accepts.

use super::{
    config_screen, dashboard, disc, explorer, file_confirm, finish, home, queue, track_config,
};
use crate::app::{App, Screen};
use crate::i18n::{Msg, t};
use ratatui::{
    Frame,
    layout::Margin,
    text::{Line, Span},
    widgets::Paragraph,
};

/// The footer's keys for the current screen and row, plus those that only the
/// help lists.
pub fn screen_keys(app: &App) -> Vec<(&'static str, Msg)> {
    let mut keys = match app.current_screen {
        Screen::Home => home::home_keys(app),
        Screen::FileExplorer => explorer::explorer_keys(app),
        Screen::FileConfirm => file_confirm::KEYS.to_vec(),
        Screen::DiscDrives => disc::drive_keys(app),
        Screen::DiscTitles => disc::title_keys(app),
        Screen::TrackConfig => track_config::track_keys(app),
        Screen::Queue => queue::queue_keys(app),
        Screen::Finish => finish::finish_keys(app),
        Screen::Configuration => config_screen::config_keys(app),
        Screen::Dependencies => config_screen::deps_keys(app),
    };
    let jumps: &[(&str, Msg)] = match app.current_screen {
        Screen::Home | Screen::TrackConfig => &[],
        Screen::FileExplorer | Screen::FileConfirm => {
            &[("Home/End", Msg::FirstLast), ("PgUp/PgDn", Msg::TenRows)]
        }
        _ => &[("Home/End", Msg::FirstLast)],
    };
    if let Some(search) = keys.iter().position(|(key, _)| *key == "/") {
        let hidden = if app.show_hidden {
            Msg::HideHidden
        } else {
            Msg::ShowHidden
        };
        keys.insert(search + 1, (".", hidden));
    }
    if let Some(tab) = keys.iter().position(|(key, _)| *key == "Tab") {
        let back = match keys[tab].1 {
            Msg::NextSection => Msg::PreviousSection,
            label => label,
        };
        keys.insert(tab + 1, ("Shift+Tab", back));
    }
    if let Some(arrows) = keys.iter().position(|(key, _)| *key == "↑↓") {
        for (n, jump) in jumps.iter().enumerate() {
            keys.insert(arrows + 1 + n, *jump);
        }
    }
    dashboard::usable(app, &keys)
}

pub fn render_help(f: &mut Frame, app: &App) {
    let palette = app.palette;
    let lang = app.config.language;
    let keys = screen_keys(app);
    let widest = |widths: &mut dyn Iterator<Item = usize>| widths.max().unwrap_or(0);
    let key_width = widest(&mut keys.iter().map(|(key, _)| Span::raw(*key).width()));
    let mut lines: Vec<Line> = keys
        .iter()
        .map(|&(key, label)| {
            let pad = " ".repeat(key_width - Span::raw(key).width() + 2);
            Line::from(vec![
                Span::raw(" "),
                Span::styled(key, palette.key_hint()),
                Span::raw(pad + t(lang, label)),
            ])
        })
        .collect();
    let shifted = |key: &str| key.len() == 1 && key.chars().all(|c| c.is_ascii_uppercase());
    if keys.iter().any(|(key, _)| shifted(key)) {
        lines.push(Line::styled(
            format!(" {}", t(lang, Msg::HelpShiftNote)),
            palette.heading(),
        ));
    }
    let close = format!(" Esc {} ", t(lang, Msg::Back));
    let text_width = widest(&mut lines.iter().map(Line::width)).max(Span::raw(&close).width() + 2);
    let width = u16::try_from(text_width + 5).unwrap_or(u16::MAX);
    let panel = palette
        .block(true)
        .title(format!(" {} ", t(lang, Msg::Help)))
        .title_bottom(Line::raw(close).right_aligned());
    let rows = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let inner = dashboard::dialog(f, panel, width, rows);
    f.render_widget(Paragraph::new(lines), inner.inner(Margin::new(1, 0)));
}
