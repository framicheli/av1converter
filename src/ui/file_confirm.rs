use crate::app::App;
use crate::i18n::{Msg, t};
use crate::utils::format_file_size;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
};

pub fn render_file_confirm(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .margin(1)
        .split(f.area());

    // Header with total count and size
    let batch = &app.queue.jobs[app.batch_start.min(app.queue.jobs.len())..];
    let total_size: u64 = batch.iter().filter_map(|j| j.source_size).sum();

    let title_text = format!(
        "{}  ({})",
        t(lang, Msg::FilesSelectedCount).replace("{n}", &batch.len().to_string()),
        format_file_size(total_size)
    );

    let title = Paragraph::new(title_text)
        .style(palette.heading())
        .alignment(Alignment::Center)
        .block(
            palette
                .block(false)
                .title(format!(" {} ", t(lang, Msg::ConfirmSelection))),
        );
    f.render_widget(title, chunks[0]);

    // File list
    let items: Vec<ListItem> = batch
        .iter()
        .enumerate()
        .map(|(i, job)| {
            let size_str = job
                .source_size
                .map_or_default(|s| format!("  [{}]", format_file_size(s)));

            let is_highlighted = i == app.file_confirm_scroll;
            let style = if is_highlighted {
                Style::default()
                    .fg(palette.success)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(palette.success)
            };

            let prefix = if is_highlighted { "> " } else { "  " };
            ListItem::new(format!("{}▷ {}{}", prefix, job.filename(), size_str)).style(style)
        })
        .collect();

    let list = List::new(items).block(
        palette
            .block(false)
            .title(format!(" {} ", t(lang, Msg::Files))),
    );
    app.file_confirm_list_state
        .select(Some(app.file_confirm_scroll));
    f.render_stateful_widget(list, chunks[1], &mut app.file_confirm_list_state);

    // Help
    let help_text = Line::from(vec![
        Span::styled("↑↓", palette.key_hint()),
        Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Navigate))),
        Span::styled("Enter", palette.key_hint()),
        Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Proceed))),
        Span::styled("Esc", palette.key_hint()),
        Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Back))),
        Span::styled("q", palette.key_hint()),
        Span::raw(format!("\u{a0}{}", t(lang, Msg::Quit))),
    ]);

    let help = Paragraph::new(help_text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(help, chunks[2]);
    super::common::render_margin_message(f, app);
}
