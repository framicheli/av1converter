use super::common::truncate_end;
use super::dashboard;
use super::icons::Icon;
use crate::app::{App, DiscState};
use crate::disc::DiscTitle;
use crate::i18n::{Msg, t};
use crate::utils::{format_duration, format_file_size};
use ratatui::{
    Frame,
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem},
};

/// Drive selection, with a last row for a disc backup on disk. Reached even
/// when the machine has no drive at all.
pub fn render_disc_drives(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let (keys, busy) = match app.disc_state {
        DiscState::Discovering => (
            vec![("Esc", Msg::Cancel), ("q", Msg::Quit)],
            Some(Msg::DiscDiscovering),
        ),
        DiscState::Cancelling => (vec![("q", Msg::Quit)], Some(Msg::Cancelling)),
        _ => (
            vec![
                ("↑↓", Msg::Navigate),
                ("Enter", Msg::Select),
                ("Esc", Msg::Back),
                ("q", Msg::Quit),
            ],
            None,
        ),
    };
    let area = dashboard::page(f, app, Msg::DiscSelectDrive, &keys, 8);
    let panel = palette.block(busy.is_none());
    if let Some(message) = busy {
        let text = format!("{} {}", palette.busy(Icon::Busy), t(lang, message));
        dashboard::state_panel(f, area, panel, &text, palette.warning);
        return;
    }
    // The disc sits under its drive so neither is shortened by the other.
    let width = usize::from(panel.inner(area).width).saturating_sub(4);
    let mark = |i| if i == app.disc_drive_cursor { ">" } else { " " };
    let mut items: Vec<ListItem> = app
        .disc_drives
        .iter()
        .enumerate()
        .map(|(i, drive)| {
            let (icon, label, color) = match drive.disc_label.as_deref() {
                Some(label) => (Icon::Disc, label, palette.text),
                None => (
                    Icon::EmptyDrive,
                    t(lang, Msg::DiscDriveEmpty),
                    palette.muted,
                ),
            };
            let name = dashboard::filename(&drive.name, width);
            ListItem::new(vec![
                Line::raw(format!("{} {} {name}", mark(i), palette.icon(icon))),
                Line::raw(format!("    {}", truncate_end(label, width))),
            ])
            .style(Style::new().fg(color))
        })
        .collect();
    let folder = format!(
        "{} {} {}",
        mark(app.disc_drives.len()),
        palette.icon(Icon::Folder),
        t(lang, Msg::DiscOpenFolder)
    );
    items.push(ListItem::new(folder).style(Style::new().fg(palette.info)));
    f.render_stateful_widget(
        List::new(items)
            .block(panel)
            .highlight_style(palette.selected()),
        area,
        &mut app.disc_drive_list_state,
    );
}

/// Title selection, with scanning and failure as states of the same screen.
pub fn render_disc_titles(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let area = dashboard::page(f, app, Msg::DiscSelectTitles, &title_keys(app), 8);
    let disc = app
        .disc_source
        .as_ref()
        .and_then(|source| source.label())
        .unwrap_or(t(lang, Msg::Unknown));
    let disc = truncate_end(disc, usize::from(area.width / 2));
    let state = match &app.disc_state {
        DiscState::Scanning => Some((
            palette.busy(Icon::Busy),
            t(lang, Msg::DiscScanning),
            palette.warning,
        )),
        DiscState::Discovering => Some((
            palette.busy(Icon::Busy),
            t(lang, Msg::DiscDiscovering),
            palette.warning,
        )),
        DiscState::Cancelling => Some((
            palette.busy(Icon::Busy),
            t(lang, Msg::Cancelling),
            palette.warning,
        )),
        DiscState::Failed(message) => {
            Some((palette.icon(Icon::Error), message.as_str(), palette.danger))
        }
        DiscState::Ready if app.disc_titles.is_empty() => Some((
            palette.icon(Icon::Warning),
            t(lang, Msg::DiscNoTitles),
            palette.warning,
        )),
        DiscState::Ready => None,
    };
    if let Some((icon, text, color)) = state {
        let panel = palette.block(false).title(format!(" {disc} "));
        dashboard::state_panel(f, area, panel, &format!("{icon} {text}"), color);
        return;
    }

    let count = t(lang, Msg::SelectedCount).replace("{n}", &app.disc_selected.len().to_string());
    let [list, detail] = dashboard::list_and_detail(area, 7);
    let mut state = app.disc_list_state;
    dashboard::rows(
        f,
        list,
        palette.block(true).title(format!(" {disc} · {count} ")),
        palette.selected(),
        &mut state,
        app.disc_titles.len(),
        |i, width| title_row(app, &app.disc_titles[i], i == app.disc_cursor, width),
    );

    app.disc_list_state = state;

    // Track summaries tell a feature from a commentary angle.
    let tracks = app
        .disc_titles
        .get(app.disc_cursor)
        .map_or_default(|title| title.tracks.iter().cloned().map(Line::from).collect());
    let panel = palette
        .block(false)
        .title(format!(" {} ", t(lang, Msg::VideoInfo)));
    app.detail_scroll = dashboard::scrolled(f, detail, panel, tracks, app.detail_scroll);
}

/// Duration and size tell titles apart, so the chapter count yields first.
fn title_row(app: &App, title: &DiscTitle, cursor: bool, width: u16) -> ListItem<'static> {
    let selected = app.disc_selected.contains(&title.id);
    let prefix = format!(
        "{} {} ",
        if cursor { ">" } else { " " },
        if selected { "[x]" } else { "[ ]" }
    );
    let mut info = format!(
        "  {}  {}",
        format_duration(title.duration),
        format_file_size(title.size_bytes)
    );
    if title.chapters > 0 {
        let chapters = t(app.config.language, Msg::DiscChapterCount)
            .replace("{n}", &title.chapters.to_string());
        let full = format!("{info}  {chapters}");
        let name = Span::raw(&title.name).width().min(24);
        if Span::raw(&full).width() + Span::raw(&prefix).width() + name < usize::from(width) {
            info = full;
        }
    }
    ListItem::new(dashboard::file_row(&prefix, &title.name, &info, width)).style(Style::new().fg(
        if selected {
            app.palette.success
        } else {
            app.palette.text
        },
    ))
}

fn title_keys(app: &App) -> Vec<(&'static str, Msg)> {
    match app.disc_state {
        DiscState::Cancelling => vec![("q", Msg::Quit)],
        DiscState::Ready if !app.disc_titles.is_empty() => vec![
            ("↑↓", Msg::Navigate),
            ("Space", Msg::Toggle),
            (
                "a",
                if app.disc_selected.len() == app.disc_titles.len() {
                    Msg::ClearAll
                } else {
                    Msg::SelectAll
                },
            ),
            ("Enter", Msg::DiscRipAction),
            ("PgUp/PgDn", Msg::VideoInfo),
            ("Esc", Msg::Back),
            ("q", Msg::Quit),
        ],
        DiscState::Scanning | DiscState::Discovering => {
            vec![("Esc", Msg::Cancel), ("q", Msg::Quit)]
        }
        _ => vec![("Esc", Msg::Back), ("q", Msg::Quit)],
    }
}
