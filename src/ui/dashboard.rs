//! Shared screen layout and display helpers. All data comes from the attached session.

use super::common::{truncate_end, wrapped_rows};
use super::icons::Icon;
use super::theme::Palette;
use crate::app::{App, DiscState};
use crate::i18n::{Language, Msg, t};
use crate::queue::{EncodingJob, JobStatus};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

/// Keep the connection, warnings and complete shortcut rows outside scrolling panels.
/// A long message gives up rows to the `content_rows` the screen needs.
pub(super) fn page(
    f: &mut Frame,
    app: &App,
    title: Msg,
    keys: &[(&'static str, Msg)],
    content_rows: u16,
) -> Rect {
    let help = footer(app, page_width(f), keys);
    page_with_footer(f, app, title, help, content_rows)
}

/// The width inside the margins of a page.
pub(super) fn page_width(f: &Frame) -> u16 {
    f.area().width.saturating_sub(2)
}

/// [`page`] with a footer the screen has laid out itself.
pub(super) fn page_with_footer(
    f: &mut Frame,
    app: &App,
    title: Msg,
    help: Vec<Line<'static>>,
    content_rows: u16,
) -> Rect {
    let area = f
        .area()
        .inner(Margin::new(1, u16::from(f.area().height >= 24)));
    let footer_rows = u16::try_from(help.len()).unwrap_or_default();
    let spare = area.height.saturating_sub(1 + footer_rows + content_rows);
    let notices = notice_rows(app, area.width);
    let notice_rows = notices.min(spare.max(1 + u16::from(app.config_is_dirty())));
    let [header, notices, content, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(notice_rows),
        Constraint::Min(3),
        Constraint::Length(footer_rows),
    ])
    .areas(area);
    f.render_widget(heading(app, title, area.width), header);
    notice(f, app, notices);
    f.render_widget(Paragraph::new(help), footer);
    content
}

/// The usable shortcuts, with the help key before going back and quitting.
pub(super) fn footer(app: &App, width: u16, keys: &[(&'static str, Msg)]) -> Vec<Line<'static>> {
    if app.is_typing() {
        shortcuts(app, width, &usable(app, keys))
    } else {
        help_footer(app, width, keys)
    }
}

/// The footer shown while no text is being typed.
pub(super) fn help_footer(
    app: &App,
    width: u16,
    keys: &[(&'static str, Msg)],
) -> Vec<Line<'static>> {
    let mut keys = usable(app, keys);
    let end = keys.iter().position(|(key, _)| matches!(*key, "Esc" | "q"));
    keys.insert(end.unwrap_or(keys.len()), ("?", Msg::Help));
    shortcuts(app, width, &keys)
}

/// While the daemon is unreachable only navigation, help, going back and
/// quitting work.
pub(super) fn usable(app: &App, keys: &[(&'static str, Msg)]) -> Vec<(&'static str, Msg)> {
    keys.iter()
        .filter(|(key, _)| {
            !app.daemon_blocked()
                || (*key == "Enter" && app.explorer_search.is_some())
                || matches!(
                    *key,
                    "↑↓" | "←→"
                        | "Tab"
                        | "Shift+Tab"
                        | "Home/End"
                        | "PgUp/PgDn"
                        | "/"
                        | "Esc"
                        | "q"
                )
        })
        .copied()
        .collect()
}

/// Clear and frame a centered dialog, returning its content area. The dialog is
/// clamped to the frame, so callers place their controls before optional text.
pub(super) fn dialog(f: &mut Frame, panel: Block<'static>, width: u16, rows: u16) -> Rect {
    let area = f.area().centered(
        Constraint::Length(width.min(f.area().width)),
        Constraint::Length(rows.saturating_add(2).min(f.area().height)),
    );
    f.render_widget(Clear, area);
    let inner = panel.inner(area);
    f.render_widget(panel, area);
    inner
}

/// Draw a scrolling list of one-line rows, formatting only the visible ones.
/// `row` receives the index and the width inside the panel.
pub(super) fn rows(
    f: &mut Frame,
    area: Rect,
    panel: Block<'static>,
    highlight: Style,
    state: &mut ListState,
    count: usize,
    row: impl Fn(usize, u16) -> ListItem<'static>,
) {
    let inner = panel.inner(area);
    if count == 0 || inner.is_empty() {
        f.render_widget(panel, area);
        return;
    }
    let height = usize::from(inner.height);
    let cursor = state.selected().unwrap_or(0).min(count - 1);
    let top = state
        .offset()
        .min(cursor)
        .min(count.saturating_sub(height))
        .max((cursor + 1).saturating_sub(height));
    *state.offset_mut() = top;
    let items = (top..count.min(top + height)).map(|i| row(i, inner.width));
    let list = List::new(items).block(panel).highlight_style(highlight);
    let mut visible = ListState::default().with_selected(Some(cursor - top));
    f.render_stateful_widget(list, area, &mut visible);
}

/// Limit a kept offset to the last full page of items that vary in height, so
/// a taller panel or a shorter list leaves no blank rows below the last item.
pub(super) fn fill_panel(state: &mut ListState, items: &[ListItem], height: u16) {
    let mut rows = 0;
    let page = items.iter().rev().take_while(|item| {
        rows += item.height();
        rows <= usize::from(height)
    });
    let last = items.len() - page.count();
    *state.offset_mut() = state.offset().min(last);
}

/// Draw wrapped text and return the scroll offset, limited to the last full page.
pub(super) fn scrolled(
    f: &mut Frame,
    area: Rect,
    panel: Block<'static>,
    lines: Vec<Line<'static>>,
    scroll: u16,
) -> u16 {
    let inner = panel.inner(area);
    let rows = lines.iter().fold(0u16, |rows, line| {
        rows.saturating_add(wrapped_rows(&line.to_string(), inner.width).max(1))
    });
    let scroll = scroll.min(rows.saturating_sub(inner.height));
    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .scroll((scroll, 0))
            .block(panel),
        area,
    );
    scroll
}

/// Center a state such as scanning, an empty list or a failure in a panel.
pub(super) fn state_panel(f: &mut Frame, area: Rect, panel: Block<'static>, text: &str, c: Color) {
    let inner = panel.inner(area);
    f.render_widget(panel, area);
    let height = wrapped_rows(text, inner.width);
    f.render_widget(
        Paragraph::new(text.to_owned())
            .centered()
            .style(Style::new().fg(c))
            .wrap(Wrap { trim: true }),
        inner.centered_vertically(Constraint::Length(height)),
    );
}

/// The selected row's details sit below the list unless both panels fit side by side.
pub(super) fn list_and_detail(area: Rect, detail_rows: u16) -> [Rect; 2] {
    if area.width >= 106 {
        Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(area.width.min(160) * 2 / 5),
        ])
        .spacing(1)
        .areas(area)
    } else {
        let height = detail_rows.min(area.height.saturating_sub(3));
        Layout::vertical([Constraint::Min(3), Constraint::Length(height)]).areas(area)
    }
}

/// Align metadata on the right without letting a long name push it off screen.
pub(super) fn file_row(prefix: &str, name: &str, metadata: &str, width: u16) -> String {
    let room =
        usize::from(width).saturating_sub(Span::raw(prefix).width() + Span::raw(metadata).width());
    let name = filename(name, room.saturating_sub(1));
    let pad = " ".repeat(room.saturating_sub(Span::raw(&name).width()));
    format!("{prefix}{name}{pad}{metadata}")
}

/// Elide the middle, keeping episode numbers and extensions. Never split a grapheme.
pub(super) fn filename(name: &str, width: usize) -> String {
    let name = name.replace(['\n', '\r', '\t'], " ");
    let span = Span::raw(&name);
    if span.width() <= width {
        return name;
    }
    if width == 0 {
        return String::new();
    }
    let pieces: Vec<_> = span
        .styled_graphemes(Style::new())
        .map(|g| g.symbol)
        .collect();
    let mut budget = width - 1;
    let mut end = pieces.len();
    let tail = budget / 2;
    for &piece in pieces.iter().rev() {
        let cells = Span::raw(piece).width();
        if cells > budget - tail {
            break;
        }
        budget -= cells;
        end -= 1;
    }
    let mut output = String::new();
    for &piece in &pieces[..end] {
        let cells = Span::raw(piece).width();
        if cells > budget {
            break;
        }
        output.push_str(piece);
        budget -= cells;
    }
    output.push('…');
    output.extend(pieces[end..].iter().copied());
    output
}

/// Always reserve space for the connection indicator, even when notices change.
pub(super) fn heading(app: &App, title: Msg, width: u16) -> Line<'static> {
    let p = app.palette;
    let lang = app.config.language;
    let (state, color) = if app.daemon_blocked() {
        (Msg::Disconnected, p.danger)
    } else {
        (Msg::Connected, p.success)
    };
    let badge = format!("{} {}", p.icon(Icon::Connection), t(lang, state));
    let available = usize::from(width).saturating_sub(Span::raw(&badge).width() + 2);
    let title = truncate_end(t(lang, title), available);
    let rule = "─".repeat(available.saturating_sub(Span::raw(&title).width()));
    Line::from(vec![
        Span::styled(title, p.heading()),
        Span::styled(format!(" {rule} "), Style::new().fg(p.border)),
        Span::styled(badge, Style::new().fg(color)),
    ])
}

/// Notices precede optional dashboard content. Keep dirty state visible independently.
pub(super) fn notice_rows(app: &App, width: u16) -> u16 {
    app.message
        .as_deref()
        .map_or(0, |s| wrapped_rows(s, width).clamp(1, 4))
        + u16::from(app.config_is_dirty())
}

pub(super) fn notice(f: &mut Frame, app: &App, mut area: Rect) {
    let p = app.palette;
    if app.config_is_dirty() && area.height > 0 {
        let warning = t(app.config.language, Msg::UnsavedChanges);
        f.render_widget(
            Line::styled(warning, Style::new().fg(p.warning)).centered(),
            area,
        );
        area.y += 1;
        area.height -= 1;
    }
    if let Some(message) = &app.message {
        f.render_widget(
            Paragraph::new(message.as_str())
                .centered()
                .style(Style::new().fg(p.message(app.message_kind)).bg(p.panel))
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

/// Pack key/label pairs as units so a key never wraps away from its action.
pub(super) fn shortcuts(
    app: &App,
    width: u16,
    actions: &[(&'static str, Msg)],
) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    let mut row = Line::default();
    for &(key, label) in actions {
        let label = t(app.config.language, label);
        let len = Span::raw(key).width() + 1 + Span::raw(label).width();
        if !row.spans.is_empty() {
            if row.width() + 2 + len > usize::from(width) {
                rows.push(row.centered());
                row = Line::default();
            } else {
                row.push_span("  ");
            }
        }
        row.push_span(Span::styled(key, app.palette.key_hint()));
        row.push_span(format!(" {label}"));
    }
    rows.push(row.centered());
    rows
}

pub(super) fn progress(status: &JobStatus) -> Option<f64> {
    match *status {
        JobStatus::Encoding { progress }
        | JobStatus::Searching { progress }
        | JobStatus::Ripping { progress }
            if progress.is_finite() =>
        {
            Some(progress.clamp(0.0, 100.0))
        }
        _ => None,
    }
}

/// The symbol and label both identify the stage on monochrome displays.
pub(super) fn stage(
    status: &JobStatus,
    lang: Language,
    p: Palette,
) -> (&'static str, &'static str, Color) {
    let (symbol, msg, color) = match status {
        JobStatus::Pending => (p.icon(Icon::Waiting), Msg::Waiting, p.muted),
        JobStatus::Analyzing => (p.busy(Icon::Busy), Msg::StatusAnalyzing, p.warning),
        JobStatus::AwaitingConfig => (p.icon(Icon::Configure), Msg::StatusConfiguring, p.info),
        JobStatus::Ready => (p.icon(Icon::Ready), Msg::StatusReady, p.info),
        JobStatus::Encoding { .. } => (p.icon(Icon::Encoding), Msg::Encoding, p.accent),
        JobStatus::Searching { .. } => (p.icon(Icon::Searching), Msg::StatusSearching, p.accent),
        JobStatus::Ripping { .. } => (p.icon(Icon::Ripping), Msg::StatusRipping, p.accent),
        JobStatus::Verifying => (p.busy(Icon::Verifying), Msg::StatusVerifying, p.accent),
        JobStatus::Done | JobStatus::DoneWithVmaf { .. } => {
            (p.icon(Icon::Success), Msg::StatusDone, p.success)
        }
        JobStatus::DoneVmafFailed { .. } => {
            (p.icon(Icon::Warning), Msg::VerificationFailed, p.warning)
        }
        JobStatus::QualityWarning { .. } => (p.icon(Icon::Warning), Msg::QualityWarning, p.warning),
        JobStatus::Skipped { reason } if reason == "Cancelled" => {
            (p.icon(Icon::Skipped), Msg::Cancelled, p.warning)
        }
        JobStatus::Skipped { .. } => (p.icon(Icon::Skipped), Msg::Skipped, p.warning),
        JobStatus::Error { .. } => (p.icon(Icon::Error), Msg::Error, p.danger),
    };
    (symbol, t(lang, msg), color)
}

pub(super) fn job_line(app: &App, job: &EncodingJob, width: u16) -> Line<'static> {
    let (icon, label, color) = stage(&job.status, app.config.language, app.palette);
    let percent = progress(&job.status).map_or_default(|v| format!(" {v:.1}%"));
    let prefix = format!("{icon} {label}{percent}  ");
    let room = usize::from(width).saturating_sub(Span::raw(&prefix).width());
    Line::from(vec![
        Span::styled(prefix, Style::new().fg(color)),
        Span::raw(filename(&job.filename(), room)),
    ])
}

/// The session percentage is interpolated only during actual encoding, not
/// during the CRF search, extraction or verification of the same job.
pub(super) fn encoding_progress(app: &App) -> Option<f64> {
    let q = &app.queue;
    let current = q.jobs.get(q.current_job_index)?;
    (app.encoding_active
        && !app.daemon_blocked()
        && q.total_jobs_to_encode > 0
        && matches!(current.status, JobStatus::Encoding {progress} if progress.is_finite()))
    .then(|| q.overall_progress().clamp(0.0, 100.0))
}

/// Encoding, disc extraction and analysis can overlap. Do not use the cursor
/// to decide what is running or treat the last snapshot as live after disconnect.
pub(super) fn activity(app: &App, width: u16) -> Vec<Line<'static>> {
    let p = app.palette;
    let lang = app.config.language;
    let mut lines = Vec::new();
    if app.daemon_blocked() {
        return lines;
    }
    let jobs = &app.queue.jobs;
    let mut running = |job: &EncodingJob| lines.push(job_line(app, job, width));
    if app.encoding_active
        && let Some(job) = jobs.get(app.queue.current_job_index)
        && matches!(
            job.status,
            JobStatus::Encoding { .. } | JobStatus::Searching { .. } | JobStatus::Verifying
        )
    {
        running(job);
    }
    if app.disc_operation_active() {
        if app.disc_state == DiscState::Cancelling {
            lines.push(Line::styled(
                t(lang, Msg::Cancelling),
                Style::new().fg(p.warning),
            ));
        } else if let Some(job) = jobs
            .iter()
            .find(|job| matches!(job.status, JobStatus::Ripping { .. }))
        {
            running(job);
        } else {
            lines.push(Line::styled(
                t(lang, Msg::DiscActivity),
                Style::new().fg(p.info),
            ));
        }
    }
    if app.analysis_active() {
        let analyzed = jobs
            .iter()
            .filter(|j| {
                !matches!(
                    j.status,
                    JobStatus::Pending | JobStatus::Ripping { .. } | JobStatus::Analyzing
                )
            })
            .count();
        lines.push(Line::styled(
            format!(
                "{} {} ({analyzed}/{})",
                p.busy(Icon::Busy),
                t(lang, Msg::AnalyzingFilesTitle),
                jobs.len()
            ),
            Style::new().fg(p.warning),
        ));
    }
    lines
}

#[cfg(test)]
mod tests;
