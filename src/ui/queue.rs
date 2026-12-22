use super::common::{translate_reason, wrapped_rows};
use super::dashboard::{self, filename, progress, stage};
use crate::app::{App, DiscState};
use crate::i18n::{Language, Msg, t};
use crate::queue::{EncodingJob, JobStatus};
use crate::utils::{format_duration, format_file_size};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Gauge, List, ListItem, ListState, Padding, Paragraph, Wrap},
};
use std::fmt::Write;

/// The top strip follows the daemon. Only the detail pane follows the cursor.
pub fn render_queue(f: &mut Frame, app: &mut App) {
    let area = f
        .area()
        .inner(Margin::new(1, u16::from(f.area().height >= 24)));
    let width = area.width;
    let activity = dashboard::activity(app, width);
    let summary = session_summary(app, width);
    let selected = app.queue.jobs.get(app.queue_cursor);
    let wide = width >= 106 && selected.is_some();
    let help = queue_help(app, width, selected);
    let [header, notice, live, stats, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(dashboard::notice_rows(app, width)),
        Constraint::Length(u16::try_from(activity.len()).unwrap_or_default()),
        Constraint::Length(u16::from(summary.is_some())),
        Constraint::Min(3),
        Constraint::Length(u16::try_from(help.len()).unwrap_or_default()),
    ])
    .areas(area);
    f.render_widget(dashboard::heading(app, Msg::ConversionQueue, width), header);
    dashboard::notice(f, app, notice);
    f.render_widget(Paragraph::new(activity), live);
    if let Some(summary) = summary {
        f.render_widget(summary, stats);
    }
    let list_area = if let Some(job) = selected {
        let [list, detail] = if wide {
            Layout::horizontal([
                Constraint::Fill(1),
                Constraint::Length(width.min(160) * 2 / 5),
            ])
            .spacing(1)
            .areas(body)
        } else {
            let rows = if matches!(job.status, JobStatus::Error { .. }) {
                9
            } else {
                6
            };
            let height = rows.min(body.height.saturating_sub(3));
            Layout::vertical([Constraint::Min(3), Constraint::Length(height)]).areas(body)
        };
        let scroll = render_detail(f, app, detail, job);
        app.detail_scroll = scroll;
        list
    } else {
        body
    };
    render_files(f, app, list_area);
    f.render_widget(Paragraph::new(help), footer);
}

/// Elapsed time and ETA describe the whole encode session, not a selected file.
fn session_summary(app: &App, width: u16) -> Option<Line<'static>> {
    let lang = app.config.language;
    let q = &app.queue;
    let mut parts = Vec::new();
    if q.total_jobs_to_encode > 0 {
        let mut session = format!(
            "{}  {}/{}",
            t(lang, Msg::Session),
            q.encoding_progress_done,
            q.total_jobs_to_encode
        );
        let progress = dashboard::encoding_progress(app);
        if let Some(percent) = progress {
            let _ = write!(session, " · {percent:.0}%");
        }
        parts.push(session);
        if app.encoding_active && !app.daemon_blocked() {
            let elapsed = q
                .elapsed_time()
                .map_or_else(|| "--:--".into(), format_duration);
            parts.push(format!("{}  {elapsed}", t(lang, Msg::Elapsed)));
            if progress.is_some() {
                let eta = q
                    .estimated_time_remaining()
                    .map_or_else(|| "--:--".into(), format_duration);
                parts.push(format!("{}  {eta}", t(lang, Msg::Eta)));
            }
        }
    }
    let (saved, amount) = q.total_space_saved();
    if saved != 0 {
        let label = if saved < 0 {
            Msg::TotalSpaceIncreased
        } else {
            Msg::TotalSpaceSaved
        };
        parts.push(format!(
            "{}  {}",
            t(lang, label),
            amount.trim_start_matches('-')
        ));
    }
    let mut line = Line::default();
    for part in parts {
        let span = Span::styled(part, Style::new().fg(app.palette.muted));
        if !line.spans.is_empty() {
            if line.width() + 3 + span.width() > usize::from(width) {
                continue;
            }
            line.push_span(Span::styled(" │ ", Style::new().fg(app.palette.border)));
        }
        line.push_span(span);
    }
    (!line.spans.is_empty()).then_some(line)
}

fn render_files(f: &mut Frame, app: &mut App, area: Rect) {
    let lang = app.config.language;
    let p = app.palette;
    let jobs = &app.queue.jobs;
    let title = format!(" {} · {} ", t(lang, Msg::Files), jobs.len());
    let panel = p.block(true).padding(Padding::horizontal(1)).title(title);
    if jobs.is_empty() {
        let inner = panel.inner(area);
        f.render_widget(panel, area);
        f.render_widget(
            Line::styled(t(lang, Msg::QueueEmpty), Style::new().fg(p.muted)).centered(),
            inner.centered_vertically(Constraint::Length(1)),
        );
        return;
    }
    // Rows are one line each. Format only visible filenames, even for large batches.
    let inner = panel.inner(area);
    let height = usize::from(inner.height.max(1));
    let cursor = app.queue_cursor.min(jobs.len() - 1);
    let top = app
        .queue_offset
        .min(cursor)
        .min(jobs.len().saturating_sub(height))
        .max((cursor + 1).saturating_sub(height));
    app.queue_offset = top;
    let selected = cursor - top;
    let items = jobs[top..]
        .iter()
        .take(height)
        .enumerate()
        .map(|(i, job)| create_queue_item(app, job, i == selected, usize::from(inner.width)));
    let list = List::new(items).block(panel).highlight_style(p.selected());
    let mut state = ListState::default().with_selected(Some(selected));
    f.render_stateful_widget(list, area, &mut state);
}

/// The file name of a queue row, followed by the crop and deinterlace its encode applies.
fn queue_item_name(job: &EncodingJob, lang: Language) -> String {
    match job.picture.and_then(|picture| picture.summary(lang)) {
        Some(picture) => format!("{} [{picture}]", job.filename()),
        None => job.filename(),
    }
}

/// Reserve the stage and percentage first. Optional metadata yields to the name.
fn create_queue_item(
    app: &App,
    job: &EncodingJob,
    cursor: bool,
    width: usize,
) -> ListItem<'static> {
    let lang = app.config.language;
    let p = app.palette;
    let (icon, label, color) = stage(&job.status, lang, p);
    let prefix = format!("{} {icon} ", if cursor { ">" } else { " " });
    let suffix = progress(&job.status).map_or_default(|v| format!(" {v:.1}%"));
    let status = format!("{label}{suffix}");
    let room = width.saturating_sub(Span::raw(&prefix).width() + Span::raw(&status).width() + 1);
    let (extra, extra_color) = match job.status {
        JobStatus::DoneWithVmaf { score } => (format!("  VMAF {score:.1}"), p.vmaf(score)),
        JobStatus::QualityWarning { vmaf, .. } => (format!("  VMAF {vmaf:.1}"), p.warning),
        JobStatus::Encoding { .. } if !job.remux_only => {
            (job.crf.map_or_default(|v| format!("  CRF {v}")), p.muted)
        }
        JobStatus::Error { ref message }
        | JobStatus::DoneVmafFailed {
            reason: ref message,
        } if room >= 36 => {
            let first = message.lines().next().unwrap_or_default();
            (
                format!(
                    ": {}",
                    super::common::truncate_end(first, (room - 26).min(36))
                ),
                color,
            )
        }
        _ => (String::new(), p.muted),
    };
    let extra = if room >= Span::raw(&extra).width() + 24 {
        extra
    } else {
        String::new()
    };
    let room = room.saturating_sub(Span::raw(&extra).width());
    let full = queue_item_name(job, lang);
    let name = if job.picture.is_some() && Span::raw(&full).width() > room {
        filename(&job.filename(), room)
    } else {
        filename(&full, room)
    };
    let pad = " ".repeat(room.saturating_sub(Span::raw(&name).width()) + 1);
    ListItem::new(Line::from(vec![
        Span::styled(prefix, Style::new().fg(color)),
        Span::raw(name),
        Span::raw(pad),
        Span::styled(status, Style::new().fg(color)),
        Span::styled(extra, Style::new().fg(extra_color)),
    ]))
}

/// Full explanations belong in the scrollable detail, never in a multi-row list item.
fn outcome(job: &EncodingJob, lang: Language) -> Option<String> {
    let complete = t(lang, Msg::Complete);
    let mut text = match &job.status {
        JobStatus::Done => complete.to_owned(),
        JobStatus::DoneWithVmaf { score } => format!("{complete} — VMAF: {score:.1}"),
        JobStatus::DoneVmafFailed { reason } => format!("VMAF: {reason}"),
        JobStatus::QualityWarning {
            vmaf,
            min_score,
            threshold,
        } => format!(
            "VMAF {vmaf:.1} · {} · {}: {threshold}",
            t(lang, Msg::VmafMinScore).replace("{score}", &format!("{min_score:.1}")),
            t(lang, Msg::ThresholdLabel)
        ),
        JobStatus::Skipped { reason } => translate_reason(lang, reason),
        JobStatus::Error { message } => message.clone(),
        _ => return None,
    };
    if matches!(
        job.status,
        JobStatus::Done | JobStatus::DoneWithVmaf { .. } | JobStatus::DoneVmafFailed { .. }
    ) && let Some((saved, percent)) = job.size_reduction()
        && percent >= 0.0
    {
        text = format!(
            "{text} — {}: {} ({percent:.1}%)",
            t(lang, Msg::ReductionLabel),
            format_file_size(saved)
        );
    }
    Some(text)
}

fn render_detail(f: &mut Frame, app: &App, area: Rect, job: &EncodingJob) -> u16 {
    let lang = app.config.language;
    let p = app.palette;
    let title = format!(
        " {} · {} / {} ",
        t(lang, Msg::SelectedFile),
        app.queue_cursor + 1,
        app.queue.jobs.len()
    );
    let panel = p.block(false).padding(Padding::horizontal(1)).title(title);
    let inner = panel.inner(area);
    f.render_widget(panel, area);
    if inner.is_empty() {
        return 0;
    }
    let mut rows = inner.rows();
    let width = usize::from(inner.width);
    let name = filename(&job.filename(), width);
    f.render_widget(Line::styled(name, p.heading()), rows.next().unwrap());
    let (icon, label, color) = stage(&job.status, lang, p);
    let label = if matches!(job.status, JobStatus::Ripping { .. })
        && app.disc_state == DiscState::Cancelling
    {
        t(lang, Msg::Cancelling)
    } else {
        label
    };
    let mut state = format!("{icon} {label}");
    if let Some(crf) = job.crf
        && !job.remux_only
    {
        let _ = write!(state, "  ·  CRF {crf}");
    }
    if let Some(row) = rows.next() {
        f.render_widget(Line::styled(state, Style::new().fg(color)), row);
    }
    if let Some(v) = progress(&job.status)
        && let Some(row) = rows.next()
    {
        f.render_widget(
            Gauge::default()
                .gauge_style(p.progress())
                .ratio(v / 100.0)
                .label(format!("{v:.1}%")),
            row,
        );
    }
    let Some(start) = rows.next() else { return 0 };
    let mut rest = Rect::new(start.x, start.y, start.width, inner.bottom() - start.y);
    let explanation = outcome(job, lang);
    let reserved = if explanation.is_some() { 3 } else { 0 };
    if rest.height > reserved {
        let info = media_info(job, lang, rest.height.saturating_sub(reserved));
        for line in info {
            f.render_widget(Line::styled(line, Style::new().fg(p.muted)), rest);
            rest.y += 1;
            rest.height -= 1;
        }
    }
    let Some(text) = explanation else { return 0 };
    let max_scroll = wrapped_rows(&text, rest.width).saturating_sub(rest.height);
    let scroll = app.detail_scroll.min(max_scroll);
    f.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: true })
            .scroll((scroll, 0)),
        rest,
    );
    scroll
}

/// Show only reported media properties; source frame rate is not encode speed.
fn media_info(job: &EncodingJob, lang: Language, available: u16) -> Vec<String> {
    let mut info = Vec::new();
    if let Some(meta) = &job.metadata {
        info.push(format!(
            "{} · {} · {}",
            meta.codec_name,
            job.resolution_string(),
            job.hdr_string()
        ));
    }
    if let Some(picture) = job.picture.and_then(|filter| filter.summary(lang)) {
        info.push(picture);
    }
    for (label, bytes) in [
        (Msg::SourceLabel, job.source_size),
        (Msg::OutputLabel, job.output_size),
    ] {
        if let Some(bytes) = bytes {
            info.push(format!("{}: {}", t(lang, label), format_file_size(bytes)));
        }
    }
    if job.metadata.is_some() {
        for (label, count) in [
            (Msg::AudioTracks, job.audio_tracks.len()),
            (Msg::SubtitleTracks, job.subtitle_tracks.len()),
        ] {
            if count > 0 {
                info.push(format!("{}: {count}", t(lang, label)));
            }
        }
    }
    info.truncate(usize::from(available));
    info
}

fn queue_help(app: &App, width: u16, selected: Option<&EncodingJob>) -> Vec<Line<'static>> {
    let mut keys = Vec::new();
    if app.queue.jobs.len() > 1 {
        keys.push(("↑↓", Msg::Navigate));
    }
    if !app.daemon_blocked() {
        if app.has_jobs_awaiting_config() {
            keys.push(("Enter", Msg::ConfirmTracks));
        } else if app.can_navigate_to_finish() {
            keys.push(("Enter", Msg::Continue));
        }
        if app.is_track_configurable(app.queue_cursor) {
            keys.push(("t", Msg::TracksTitle));
        }
        keys.push(("a", Msg::AddToQueue));
        if app.can_clear_finished() {
            keys.push(("C", Msg::ClearFinished));
        }
        if app.can_remove_job(app.queue_cursor) {
            keys.push(("x", Msg::RemoveFromQueue));
        }
        if app.queue.can_move_ready_up(app.queue_cursor) {
            keys.push(("K", Msg::MoveUp));
        }
        if selected.is_some_and(|job| job.status.is_terminal()) {
            keys.push(("PgUp/PgDn", Msg::ScrollDetails));
        }
    }
    if app.disc_state != DiscState::Cancelling && (!app.daemon_blocked() || !app.work_active()) {
        let action = if app.disc_operation_active() {
            Msg::CancelDiscTitle
        } else if app.analysis_active() {
            Msg::CancelAnalysisTitle
        } else if app.encoding_active {
            Msg::CancelEncodingTitle
        } else {
            Msg::Back
        };
        keys.push(("Esc", action));
    }
    if !app.daemon_blocked() {
        if app.analysis_active() && app.disc_operation_active() {
            keys.push(("A", Msg::CancelAnalysisTitle));
        }
        if app.encoding_active && (app.disc_operation_active() || app.analysis_active()) {
            keys.push(("E", Msg::CancelEncodingTitle));
        }
    }
    keys.push(("q", Msg::Quit));
    dashboard::shortcuts(app, width, &keys)
}

#[cfg(test)]
mod tests {
    use super::queue_item_name;
    use crate::analyzer::picture::{FieldTreatment, PictureFilter};
    use crate::i18n::Language;
    use crate::queue::EncodingJob;

    #[test]
    fn a_queue_row_names_the_picture_processing_of_its_encode() {
        let mut job = EncodingJob::new(std::path::PathBuf::from("/nonexistent/TITLE_t01.mkv"));
        assert_eq!(queue_item_name(&job, Language::English), "TITLE_t01.mkv");
        job.set_picture(PictureFilter {
            crop: None,
            fields: FieldTreatment::InverseTelecine,
        });
        assert_eq!(
            queue_item_name(&job, Language::English),
            "TITLE_t01.mkv [inverse telecined]"
        );
        job.set_picture(PictureFilter::default());
        assert_eq!(queue_item_name(&job, Language::English), "TITLE_t01.mkv");
    }

    #[test]
    fn a_searching_row_shows_the_phase_and_its_progress() {
        let app = crate::app::tests::empty_app();
        let mut job = EncodingJob::new("film.mkv".into());
        job.status = crate::queue::JobStatus::Searching { progress: 42.0 };
        job.crf = Some(28);
        let expected = "  ◇ film.mkv Finding CRF... 42.0%";
        let item = super::create_queue_item(
            &app,
            &job,
            false,
            ratatui::text::Span::raw(expected).width(),
        );
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 1)).unwrap();
        terminal
            .draw(|f| f.render_widget(ratatui::widgets::List::new([item]), f.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let row: String = (0..60).map(|x| buffer[(x, 0)].symbol()).collect();
        assert_eq!(row.trim_end(), expected);
    }
}
