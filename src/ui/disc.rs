use crate::app::{App, DiscState};
use crate::i18n::{Msg, t};
use crate::utils::{format_duration, format_file_size};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};

/// Drive selection, with a last row for a disc backup on disk. Reached even
/// when the machine has no drive at all.
pub fn render_disc_drives(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let chunks = layout(f);

    f.render_widget(title_bar(palette, t(lang, Msg::DiscSelectDrive)), chunks[0]);

    if matches!(
        app.disc_state,
        DiscState::Discovering | DiscState::Cancelling
    ) {
        let message = if app.disc_state == DiscState::Discovering {
            Msg::DiscDiscovering
        } else {
            Msg::Cancelling
        };
        f.render_widget(
            Paragraph::new(t(lang, message))
                .alignment(Alignment::Center)
                .style(Style::default().fg(palette.warning))
                .block(palette.block(false)),
            chunks[1],
        );
        f.render_widget(Paragraph::new(""), chunks[2]);
        let keys = if app.disc_state == DiscState::Discovering {
            vec![("Esc", t(lang, Msg::Cancel)), ("q", t(lang, Msg::Quit))]
        } else {
            vec![("q", t(lang, Msg::Quit))]
        };
        f.render_widget(help(palette, &keys), chunks[3]);
        return;
    }

    let rows = app
        .disc_drives
        .iter()
        .map(|drive| {
            let label = drive
                .disc_label
                .as_deref()
                .unwrap_or(t(lang, Msg::DiscDriveEmpty));
            format!("{} — {label}", drive.name)
        })
        .chain(std::iter::once(t(lang, Msg::DiscOpenFolder).to_string()));

    let items: Vec<ListItem> = rows
        .enumerate()
        .map(|(i, row)| {
            let prefix = if i == app.disc_drive_cursor {
                "> "
            } else {
                "  "
            };
            ListItem::new(format!("{prefix}{row}")).style(Style::default().add_modifier(
                if i == app.disc_drive_cursor {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                },
            ))
        })
        .collect();

    f.render_stateful_widget(
        List::new(items).block(palette.block(false)),
        chunks[1],
        &mut app.disc_drive_list_state,
    );
    if let Some(message) = app.message.as_deref() {
        f.render_widget(
            Paragraph::new(message)
                .alignment(Alignment::Center)
                .style(Style::default().fg(palette.message(app.message_kind)))
                .wrap(Wrap { trim: true })
                .block(
                    palette
                        .block(false)
                        .title(format!(" {} ", t(lang, Msg::Notice))),
                ),
            chunks[2],
        );
    }
    f.render_widget(
        help(
            palette,
            &[
                ("↑↓", t(lang, Msg::Navigate)),
                ("Enter", t(lang, Msg::Select)),
                ("Esc", t(lang, Msg::Back)),
                ("q", t(lang, Msg::Quit)),
            ],
        ),
        chunks[3],
    );
}

/// Title selection, with scanning and failure as states of the same screen.
#[allow(clippy::too_many_lines)]
pub fn render_disc_titles(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let chunks = layout(f);

    let disc = app
        .disc_source
        .as_ref()
        .and_then(|source| source.label())
        .unwrap_or(t(lang, Msg::Unknown))
        .to_string();
    f.render_widget(
        title_bar(
            palette,
            &format!("{} — {disc}", t(lang, Msg::DiscSelectTitles)),
        ),
        chunks[0],
    );

    match &app.disc_state {
        DiscState::Scanning => {
            f.render_widget(
                Paragraph::new(t(lang, Msg::DiscScanning))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(palette.warning))
                    .block(palette.block(false)),
                chunks[1],
            );
        }
        DiscState::Discovering => {
            f.render_widget(
                Paragraph::new(t(lang, Msg::DiscDiscovering))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(palette.warning))
                    .block(palette.block(false)),
                chunks[1],
            );
        }
        DiscState::Cancelling => {
            f.render_widget(
                Paragraph::new(t(lang, Msg::Cancelling))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(palette.warning))
                    .block(palette.block(false)),
                chunks[1],
            );
        }
        DiscState::Failed(message) => {
            f.render_widget(
                Paragraph::new(message.clone())
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(palette.danger))
                    .wrap(Wrap { trim: true })
                    .block(palette.block(false)),
                chunks[1],
            );
        }
        DiscState::Ready if app.disc_titles.is_empty() => {
            f.render_widget(
                Paragraph::new(t(lang, Msg::DiscNoTitles))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(palette.warning))
                    .block(palette.block(false)),
                chunks[1],
            );
        }
        DiscState::Ready => {
            let items: Vec<ListItem> = app
                .disc_titles
                .iter()
                .enumerate()
                .map(|(i, title)| {
                    let selected = app.disc_selected.contains(&title.id);
                    let cursor = i == app.disc_cursor;
                    let chapters = if title.chapters > 0 {
                        format!(
                            "  {}",
                            t(lang, Msg::DiscChapterCount)
                                .replace("{n}", &title.chapters.to_string())
                        )
                    } else {
                        String::new()
                    };
                    ListItem::new(format!(
                        "{}{} {} — {}  {}{chapters}",
                        if cursor { "> " } else { "  " },
                        if selected { "[x]" } else { "[ ]" },
                        title.name,
                        format_duration(title.duration),
                        format_file_size(title.size_bytes),
                    ))
                    .style(
                        Style::default()
                            .fg(if selected {
                                palette.success
                            } else {
                                palette.text
                            })
                            .add_modifier(if cursor {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    )
                })
                .collect();

            f.render_stateful_widget(
                List::new(items).block(palette.block(false)),
                chunks[1],
                &mut app.disc_list_state,
            );
        }
    }

    // Track summaries for the title under the cursor, which tell a feature
    // from a commentary angle.
    let detail = app.message.clone().unwrap_or_else(|| {
        app.disc_titles
            .get(app.disc_cursor)
            .filter(|_| app.disc_state == DiscState::Ready)
            .map_or_default(|title| title.tracks.join("\n"))
    });
    f.render_widget(
        Paragraph::new(detail)
            .wrap(Wrap { trim: true })
            .scroll((app.detail_scroll, 0))
            .block(
                palette
                    .block(false)
                    .title(format!(" {} ", t(lang, Msg::VideoInfo))),
            ),
        chunks[2],
    );

    let keys: Vec<(&str, &str)> = if app.disc_state == DiscState::Cancelling {
        vec![("q", t(lang, Msg::Quit))]
    } else if matches!(app.disc_state, DiscState::Ready) && !app.disc_titles.is_empty() {
        vec![
            ("↑↓", t(lang, Msg::Navigate)),
            ("Space", t(lang, Msg::Toggle)),
            (
                "a",
                t(
                    lang,
                    if app.disc_selected.len() == app.disc_titles.len() {
                        Msg::ClearAll
                    } else {
                        Msg::SelectAll
                    },
                ),
            ),
            ("Enter", t(lang, Msg::DiscRipAction)),
            ("PgUp/PgDn", t(lang, Msg::VideoInfo)),
            ("Esc", t(lang, Msg::Back)),
            ("q", t(lang, Msg::Quit)),
        ]
    } else {
        vec![
            (
                "Esc",
                t(
                    lang,
                    if app.disc_state == DiscState::Scanning {
                        Msg::Cancel
                    } else {
                        Msg::Back
                    },
                ),
            ),
            ("q", t(lang, Msg::Quit)),
        ]
    };
    f.render_widget(help(palette, &keys), chunks[3]);
}

fn layout(f: &Frame) -> std::rc::Rc<[ratatui::layout::Rect]> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(7),
            Constraint::Length(3),
        ])
        .margin(1)
        .split(f.area())
}

fn title_bar(palette: super::theme::Palette, text: &str) -> Paragraph<'static> {
    Paragraph::new(text.to_string())
        .style(palette.heading())
        .alignment(Alignment::Center)
        .block(palette.block(false))
}

fn help(palette: super::theme::Palette, keys: &[(&str, &str)]) -> Paragraph<'static> {
    let spans: Vec<Span> = keys
        .iter()
        .flat_map(|(key, label)| {
            [
                Span::styled((*key).to_string(), palette.key_hint()),
                Span::raw(format!("\u{a0}{label}  ")),
            ]
        })
        .collect();
    Paragraph::new(Line::from(spans))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
}
