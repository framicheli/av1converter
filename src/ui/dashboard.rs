//! Shared Home and Queue components. All data comes from the attached session.

use super::common::{truncate_end, wrapped_rows};
use super::theme::Palette;
use crate::app::{App, DiscState};
use crate::i18n::{Language, Msg, t};
use crate::queue::{EncodingJob, JobStatus};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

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
    let badge = format!("● {}", t(lang, state));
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
        JobStatus::Pending => ("○", Msg::Waiting, p.muted),
        JobStatus::Analyzing => ("◐", Msg::StatusAnalyzing, p.warning),
        JobStatus::AwaitingConfig => ("◑", Msg::StatusConfiguring, p.info),
        JobStatus::Ready => ("●", Msg::StatusReady, p.info),
        JobStatus::Encoding { .. } => ("▶", Msg::Encoding, p.accent),
        JobStatus::Searching { .. } => ("◇", Msg::StatusSearching, p.accent),
        JobStatus::Ripping { .. } => ("⟳", Msg::StatusRipping, p.accent),
        JobStatus::Verifying => ("◈", Msg::StatusVerifying, p.accent),
        JobStatus::Done | JobStatus::DoneWithVmaf { .. } => ("✓", Msg::StatusDone, p.success),
        JobStatus::DoneVmafFailed { .. } => ("⚠", Msg::VerificationFailed, p.warning),
        JobStatus::QualityWarning { .. } => ("⚠", Msg::QualityWarning, p.warning),
        JobStatus::Skipped { reason } if reason == "Cancelled" => ("⊘", Msg::Cancelled, p.warning),
        JobStatus::Skipped { .. } => ("⊘", Msg::Skipped, p.warning),
        JobStatus::Error { .. } => ("✗", Msg::Error, p.danger),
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
                "◐ {} ({analyzed}/{})",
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
