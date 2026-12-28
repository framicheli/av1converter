use super::common::{translate_reason, wrapped_rows};
use super::dashboard::{self, filename, stage};
use super::icons::Icon;
use crate::app::App;
use crate::i18n::{Language, Msg, quality_description, t};
use crate::queue::{EncodingJob, JobStatus};
use crate::utils::{format_duration, format_file_size};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{ListItem, Padding, Paragraph, Wrap},
};

pub(super) fn finish_keys(app: &App) -> Vec<(&'static str, Msg)> {
    let mut keys = Vec::new();
    if app.queue.jobs.len() > 1 {
        keys.push(("↑↓", Msg::Navigate));
    }
    keys.push(("PgUp/PgDn", Msg::ScrollDetails));
    let selected = app.queue.jobs.get(app.finish_cursor);
    if selected.is_some_and(|job| job.finished_output().is_some()) {
        keys.push(("y", Msg::CopyPath));
    }
    if app.can_retry(app.finish_cursor) {
        keys.push(("r", Msg::Retry));
    }
    if app.can_retry_all() {
        keys.push(("R", Msg::RetryAll));
    }
    keys.extend([
        ("Enter", Msg::NewConversion),
        ("Esc", Msg::Back),
        ("q", Msg::Quit),
    ]);
    keys
}

/// Outcome and totals, then the results list and the selected file's details.
/// A single file needs no list.
pub fn render_finish(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let count = app.queue.jobs.len();
    let area = dashboard::page(f, app, Msg::ResultTitle, &finish_keys(app), 8);

    let summary = summary(app);
    let rows = summary
        .iter()
        .map(|line| wrapped_rows(&line.to_string(), area.width))
        .sum();
    let [top, body] = Layout::vertical([Constraint::Length(rows), Constraint::Min(5)]).areas(area);
    f.render_widget(
        Paragraph::new(summary).centered().wrap(Wrap { trim: true }),
        top,
    );

    let detail = if count > 1 {
        let [list, detail] = dashboard::list_and_detail(body, 9);
        let mut state = app.finish_list_state;
        state.select(Some(app.finish_cursor));
        dashboard::rows(
            f,
            list,
            palette
                .block(true)
                .padding(Padding::horizontal(1))
                .title(format!(" {} · {count} ", t(lang, Msg::Results))),
            palette.selected(),
            &mut state,
            count,
            |i, width| result_row(app, &app.queue.jobs[i], i == app.finish_cursor, width),
        );
        app.finish_list_state = state;
        detail
    } else {
        body
    };
    let Some(job) = app.queue.jobs.get(app.finish_cursor) else {
        return;
    };
    let panel = palette
        .block(count == 1)
        .padding(Padding::horizontal(1))
        .title(format!(" {} ", t(lang, Msg::SelectedFile)));
    let width = usize::from(panel.inner(detail).width);
    let lines = result_lines(app, job, width);
    app.detail_scroll = dashboard::scrolled(f, detail, panel, lines, app.detail_scroll);
}

/// The symbol, heading and color of the overall outcome. It is a success only
/// when every job finished cleanly.
fn outcome(app: &App) -> (&'static str, &'static str, Color) {
    let p = app.palette;
    let lang = app.config.language;
    let q = &app.queue;
    let clean =
        |job: &EncodingJob| matches!(job.status, JobStatus::Done | JobStatus::DoneWithVmaf { .. });
    if !q.jobs.is_empty() && q.jobs.iter().all(clean) {
        (
            p.icon(Icon::Success),
            t(lang, Msg::ConversionComplete),
            p.success,
        )
    } else if let [job] = q.jobs.as_slice() {
        stage(&job.status, lang, p)
    } else if q.error_count > 0 && q.converted_count > 0 {
        (
            p.icon(Icon::Error),
            t(lang, Msg::FinishedWithErrors),
            p.danger,
        )
    } else if q.error_count > 0 {
        (p.icon(Icon::Error), t(lang, Msg::Errors), p.danger)
    } else {
        (p.icon(Icon::Warning), t(lang, Msg::Summary), p.warning)
    }
}

/// The overall outcome with the counts and totals of several files.
fn summary(app: &App) -> Vec<Line<'static>> {
    let p = app.palette;
    let lang = app.config.language;
    let q = &app.queue;
    let warnings = q
        .jobs
        .iter()
        .filter(|job| {
            matches!(
                job.status,
                JobStatus::QualityWarning { .. } | JobStatus::DoneVmafFailed { .. }
            )
        })
        .count();
    let (icon, heading, color) = outcome(app);
    let mut lines = vec![Line::styled(
        format!("{icon} {heading}"),
        p.heading().fg(color),
    )];
    if q.jobs.len() == 1 {
        return lines;
    }

    // Non-breaking spaces keep each count with its label when the row wraps.
    let mut counts = Line::default();
    for (icon, label, count, color) in [
        (
            p.icon(Icon::Success),
            Msg::Converted,
            q.converted_count,
            p.success,
        ),
        (
            p.icon(Icon::Warning),
            Msg::QualityWarning,
            warnings,
            p.warning,
        ),
        (
            p.icon(Icon::Skipped),
            Msg::Skipped,
            q.skipped_count.saturating_sub(q.cancelled_count),
            p.warning,
        ),
        (
            p.icon(Icon::Skipped),
            Msg::Cancelled,
            q.cancelled_count,
            p.warning,
        ),
        (p.icon(Icon::Error), Msg::Errors, q.error_count, p.danger),
    ] {
        if count > 0 || label == Msg::Converted {
            if !counts.spans.is_empty() {
                counts.push_span("   ");
            }
            let text = format!("{icon} {}: {count}", t(lang, label)).replace(' ', "\u{a0}");
            counts.push_span(Span::styled(text, Style::new().fg(color)));
        }
    }
    lines.push(counts);

    let (saved, amount) = q.total_space_saved();
    let mut totals = Line::default();
    if saved != 0 {
        let (label, color) = if saved < 0 {
            (Msg::TotalSpaceIncreased, p.danger)
        } else {
            (Msg::TotalSpaceSaved, p.success)
        };
        totals.push_span(Span::styled(
            format!("{}: {}", t(lang, label), amount.trim_start_matches('-'))
                .replace(' ', "\u{a0}"),
            Style::new().fg(color),
        ));
    }
    if let Some(elapsed) = q.elapsed_time() {
        if !totals.spans.is_empty() {
            totals.push_span("   ");
        }
        totals.push_span(
            format!("{}: {}", t(lang, Msg::TotalTime), format_duration(elapsed))
                .replace(' ', "\u{a0}"),
        );
    }
    if !totals.spans.is_empty() {
        lines.push(totals);
    }
    lines
}

/// Everything known about one result. Failures and what happened to the source
/// come before sizes so they stay visible without scrolling.
fn result_lines(app: &App, job: &EncodingJob, width: usize) -> Vec<Line<'static>> {
    let p = app.palette;
    let lang = app.config.language;
    let (icon, label, color) = stage(&job.status, lang, p);
    let mut lines = vec![
        Line::styled(filename(&job.filename(), width), p.heading()),
        Line::styled(format!("{icon} {label}"), Style::new().fg(color)),
    ];
    let field = |label: &str, value: String, color: Color| {
        Line::from(vec![
            Span::styled(format!("{label}: "), Style::new().fg(p.muted)),
            Span::styled(value, Style::new().fg(color)),
        ])
    };
    match &job.status {
        JobStatus::DoneWithVmaf { score } => lines.push(field(
            "VMAF",
            format!("{score:.1} ({})", quality_description(lang, *score)),
            p.vmaf(*score),
        )),
        JobStatus::QualityWarning {
            vmaf,
            min_score,
            threshold,
        } => lines.push(field(
            "VMAF",
            format!(
                "{vmaf:.1} (min {min_score:.1}) · {}: {threshold}",
                t(lang, Msg::ThresholdLabel)
            ),
            p.warning,
        )),
        JobStatus::DoneVmafFailed { reason: text }
        | JobStatus::Skipped { reason: text }
        | JobStatus::Error { message: text } => {
            let text = translate_reason(lang, text);
            if text != label {
                lines.extend(
                    text.lines()
                        .map(|line| Line::styled(line.to_owned(), Style::new().fg(color))),
                );
            }
        }
        _ => {}
    }
    if let Some((mut text, deleted)) = source_outcome(job, lang) {
        if deleted {
            text = format!("{} {text}", p.icon(Icon::Warning));
        }
        lines.push(Line::styled(
            text,
            Style::new().fg(if deleted { p.warning } else { p.info }),
        ));
    }
    if let Some(path) = job.finished_output() {
        let label = t(lang, Msg::OutputFileLabel);
        lines.push(field(label, path.to_string_lossy().into_owned(), p.text));
    }
    for (label, bytes) in [
        (Msg::SourceLabel, job.source_size),
        (Msg::OutputLabel, job.output_size),
    ] {
        if let Some(bytes) = bytes {
            lines.push(field(t(lang, label), format_file_size(bytes), p.text));
        }
    }
    if let Some((saved, percent)) = job.size_reduction() {
        let (label, bytes, color) = if percent < 0.0 {
            let grown = job
                .output_size
                .zip(job.source_size)
                .map_or(0, |(output, source)| output.saturating_sub(source));
            (Msg::SizeIncrease, grown, p.danger)
        } else {
            (Msg::ReductionLabel, saved, p.success)
        };
        let value = format!("{} ({:.1}%)", format_file_size(bytes), percent.abs());
        lines.push(field(t(lang, label), value, color));
    }
    if let Some(codec) = job.experimental() {
        let codec = codec.display_name().to_owned();
        lines.push(field(t(lang, Msg::GroupVideo), codec, p.text));
    }
    if let Some(crf) = job.crf {
        lines.push(field(job.quality_label(), crf.to_string(), p.text));
    }
    if let Some(picture) = job.picture.and_then(|picture| picture.summary(lang)) {
        lines.push(field(t(lang, Msg::GroupVideo), picture, p.text));
    }
    if app.queue.jobs.len() == 1
        && let Some(elapsed) = app.queue.elapsed_time()
    {
        lines.push(field(
            t(lang, Msg::TimeLabel),
            format_duration(elapsed),
            p.text,
        ));
    }
    lines
}

/// What happened to the source and whether it was deleted. A finished encode
/// whose verification failed, and any experimental one, always says that its
/// source is still there.
fn source_outcome(job: &EncodingJob, lang: Language) -> Option<(String, bool)> {
    if job.source_deleted {
        Some((t(lang, Msg::SourceFileDeleted).to_owned(), true))
    } else if job.source_kept_vmaf.is_some() || job.source_kept_reason.is_some() {
        Some((source_kept_text(job, lang), false))
    } else if matches!(
        job.status,
        JobStatus::QualityWarning { .. } | JobStatus::DoneVmafFailed { .. }
    ) || (job.experimental().is_some()
        && matches!(job.status, JobStatus::Done | JobStatus::DoneWithVmaf { .. }))
    {
        Some((t(lang, Msg::SourceKept).to_owned(), false))
    } else {
        None
    }
}

/// "Source kept" with the reason: the VMAF score that failed the job's
/// threshold (the mean, or the minimum when only the minimum is below it), or
/// the recorded keep reason of a job that met the threshold.
fn source_kept_text(job: &EncodingJob, lang: Language) -> String {
    let kept = t(lang, Msg::SourceKept);
    if let Some(reason) = job.source_kept_reason {
        return format!("{kept} ({})", t(lang, reason.msg()));
    }
    match job.status {
        JobStatus::QualityWarning {
            vmaf,
            min_score,
            threshold,
        } => {
            let score = if vmaf < threshold {
                format!("VMAF {vmaf:.1}")
            } else {
                format!("VMAF min {min_score:.1}")
            };
            format!("{kept} ({score} < {threshold})")
        }
        _ => kept.to_string(),
    }
}

/// The stage of an unsuccessful job is always shown. The source outcome, score
/// and size change follow in that order while the name keeps enough room.
fn result_row(app: &App, job: &EncodingJob, cursor: bool, width: u16) -> ListItem<'static> {
    let p = app.palette;
    let lang = app.config.language;
    let (icon, label, color) = stage(&job.status, lang, p);
    let prefix = format!("{} {icon} ", if cursor { ">" } else { " " });
    let mut room = usize::from(width).saturating_sub(Span::raw(&prefix).width());
    let mut columns = Vec::new();
    let mut push = |text: String, color: Color, required: bool| {
        let text = format!("  {text}");
        let cells = Span::raw(&text).width();
        if required || room >= cells + 20 {
            room = room.saturating_sub(cells);
            columns.push(Span::styled(text, Style::new().fg(color)));
        }
    };
    if !matches!(job.status, JobStatus::Done | JobStatus::DoneWithVmaf { .. }) {
        push(label.to_owned(), color, true);
    }
    if let Some((_, deleted)) = source_outcome(job, lang) {
        let (tag, color) = if deleted {
            (Msg::SourceDeletedTag, p.warning)
        } else {
            (Msg::SourceKeptTag, p.info)
        };
        push(t(lang, tag).to_owned(), color, false);
    }
    match job.status {
        JobStatus::DoneWithVmaf { score } => {
            push(format!("VMAF {score:.1}"), p.vmaf(score), false);
        }
        JobStatus::QualityWarning { vmaf, .. } => {
            push(format!("VMAF {vmaf:.1}"), p.warning, false);
        }
        _ => {}
    }
    // A positive percentage means the output grew.
    if let Some((_, percent)) = job.size_reduction() {
        push(format!("{:+.1}%", -percent), p.muted, false);
    }
    let name = filename(&job.filename(), room);
    let pad = " ".repeat(room.saturating_sub(Span::raw(&name).width()));
    let mut line = Line::from(vec![
        Span::styled(prefix, Style::new().fg(color)),
        Span::raw(name),
        Span::raw(pad),
    ]);
    line.extend(columns);
    ListItem::new(line)
}

#[cfg(test)]
mod tests {
    use super::source_kept_text;
    use crate::encoder::KeepReason;
    use crate::i18n::Language;
    use crate::queue::{EncodingJob, JobStatus};

    fn job_with(status: JobStatus) -> EncodingJob {
        let mut job = EncodingJob::new(std::path::PathBuf::from("clip.mkv"));
        job.status = status;
        job
    }

    #[test]
    fn a_kept_source_names_the_score_below_the_jobs_threshold() {
        let min_failed = job_with(JobStatus::QualityWarning {
            vmaf: 96.0,
            min_score: 80.25,
            threshold: 95.5,
        });
        let mean_failed = job_with(JobStatus::QualityWarning {
            vmaf: 93.0,
            min_score: 70.0,
            threshold: 95.0,
        });

        assert_eq!(
            source_kept_text(&min_failed, Language::English),
            "Source kept (VMAF min 80.2 < 95.5)"
        );
        assert_eq!(
            source_kept_text(&mean_failed, Language::English),
            "Source kept (VMAF 93.0 < 95)"
        );
    }

    fn detail(job: &EncodingJob) -> String {
        let mut app = crate::app::tests::empty_app();
        app.config.language = Language::English;
        super::result_lines(&app, job, 60)
            .iter()
            .map(ToString::to_string)
            .chain([String::new()])
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_details_name_the_crf_and_picture_changes_of_the_encode() {
        use crate::analyzer::picture::{Crop, FieldTreatment, PictureFilter};
        let mut job = job_with(JobStatus::DoneWithVmaf { score: 97.0 });
        assert!(!detail(&job).contains("CRF"));
        assert!(!detail(&job).contains("Picture"));
        job.crf = Some(28);
        job.set_picture(PictureFilter {
            crop: None,
            fields: FieldTreatment::InverseTelecine,
        });
        assert!(detail(&job).contains("VMAF: 97.0"));
        assert!(detail(&job).contains("CRF: 28\nPicture: inverse telecined\n"));
        job.set_picture(PictureFilter {
            crop: Some(Crop {
                width: 720,
                height: 432,
                x: 0,
                y: 24,
            }),
            fields: FieldTreatment::Deinterlace {
                top_field_first: false,
            },
        });
        assert!(detail(&job).contains("Picture: cropped to 720×432, deinterlaced\n"));
    }

    #[test]
    fn a_failed_verification_says_the_source_is_kept_without_inventing_a_reason() {
        let failed = job_with(JobStatus::DoneVmafFailed {
            reason: "libvmaf crashed".into(),
        });
        let text = detail(&failed);
        assert!(text.contains("⚠ Verification failed\nlibvmaf crashed\nSource kept\n"));
        assert!(!text.contains("Success"));

        let mut deleted = job_with(JobStatus::DoneWithVmaf { score: 97.0 });
        assert!(!detail(&deleted).contains("Source"));
        deleted.source_deleted = true;
        assert!(detail(&deleted).contains("⚠ Source file deleted\n"));
    }

    #[test]
    fn a_passing_job_that_kept_its_source_names_the_reason() {
        let mut job = job_with(JobStatus::DoneWithVmaf { score: 97.0 });
        job.source_kept_reason = Some(KeepReason::AudioTranscoded);

        assert_eq!(
            source_kept_text(&job, Language::English),
            "Source kept (audio was transcoded and VMAF does not verify it)"
        );
    }
}
