use super::dashboard;
use super::icons::Icon;
use crate::app::App;
use crate::i18n::{Msg, t};
use crate::utils::format_file_size;
use ratatui::{Frame, style::Style, widgets::ListItem};

pub(super) const KEYS: [(&str, Msg); 4] = [
    ("↑↓", Msg::Navigate),
    ("Enter", Msg::Proceed),
    ("Esc", Msg::Back),
    ("q", Msg::Quit),
];

pub fn render_file_confirm(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let area = dashboard::page(f, app, Msg::ConfirmSelection, &KEYS, 8);
    let batch = &app.queue.jobs[app.batch_start.min(app.queue.jobs.len())..];
    let total_size: u64 = batch.iter().filter_map(|j| j.source_size).sum();
    let count =
        t(app.config.language, Msg::FilesSelectedCount).replace("{n}", &batch.len().to_string());
    let panel = palette
        .block(true)
        .title(format!(" {count} · {} ", format_file_size(total_size)));
    app.file_confirm_list_state
        .select(Some(app.file_confirm_scroll));
    dashboard::rows(
        f,
        area,
        panel,
        palette.selected(),
        &mut app.file_confirm_list_state,
        batch.len(),
        |i, width| {
            let cursor = if i == app.file_confirm_scroll {
                ">"
            } else {
                " "
            };
            let prefix = format!("{cursor} {} ", palette.icon(Icon::Video));
            let size = batch[i]
                .source_size
                .map_or_default(|size| format!(" {}", format_file_size(size)));
            let row = dashboard::file_row(&prefix, &batch[i].filename(), &size, width);
            ListItem::new(row).style(Style::new().fg(palette.success))
        },
    );
}
