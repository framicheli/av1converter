use super::common::{truncate_end, wrapped_rows};
use super::dashboard;
use super::icons::Icon;
use super::theme::Palette;
use crate::analyzer::{DvMode, HdrType};
use crate::app::{App, TrackFocus};
use crate::config::VideoCodec;
use crate::i18n::{Language, Msg, t};
use crate::queue::EncodingJob;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{ListItem, Paragraph, Wrap},
};

#[allow(clippy::too_many_lines)]
pub fn render_track_config(f: &mut Frame, app: &mut App) {
    let mut keys = track_keys(app);
    keys.retain(|(key, _)| !HELP_ONLY.contains(key));
    let Some(job) = app.current_config_job() else {
        dashboard::page(f, app, Msg::TracksTitle, &keys, 0);
        return;
    };
    let palette = app.palette;
    let lang = app.config.language;
    let locked = !app.is_track_configurable(app.queue.config_job_index);

    // Resolved to the bitrate the encoder is asked for, including
    // already-Opus tracks, which are left alone.
    let output = job.output_path.clone().unwrap_or_default();
    let plan = job
        .track_selection
        .resolve_for(&job.audio_tracks, &app.config.audio, &output);

    let audio_data: Vec<AudioRow> = job
        .audio_tracks
        .iter()
        .map(|track| AudioRow {
            name: track.display_name(),
            bitrate: track.bitrate_string(),
            sample_rate: track.sample_rate_string(),
            selected: job.track_selection.audio_indices.contains(&track.index),
            marked_opus: job.track_selection.is_opus(track.index),
            opus_kbps: plan
                .audio
                .iter()
                .find(|p| p.source_index == track.index)
                .and_then(|p| p.opus_kbps),
        })
        .collect();

    let subtitle_data: Vec<SubtitleRow> = job
        .subtitle_tracks
        .iter()
        .map(|track| SubtitleRow {
            // The shared name marks forced tracks in English; the row translates it.
            name: track
                .display_name()
                .replacen(" [Forced]", "", usize::from(track.forced)),
            forced: track.forced,
            selected: job.track_selection.subtitle_indices.contains(&track.index),
            dropped: crate::tracks::subtitle_codecs_for(&output, std::slice::from_ref(track))
                .first()
                .is_some_and(Option::is_none),
        })
        .collect();

    // Reserve the file details, both track panels and the Continue button.
    let text_width = f.area().width.saturating_sub(4);
    let info = info_lines(app, job, locked, usize::from(text_width));
    let info_rows: u16 = info
        .iter()
        .map(|line| wrapped_rows(&line.to_string(), text_width))
        .sum::<u16>()
        + 2;
    let area = dashboard::page(f, app, Msg::TracksTitle, &keys, info_rows + 7);
    let [info_area, tracks, button] = Layout::vertical([
        Constraint::Length(info_rows),
        Constraint::Min(6),
        Constraint::Length(u16::from(!locked)),
    ])
    .areas(area);
    let (number, count) = file_position(app);
    let mut title = format!(" {} ", t(lang, Msg::VideoInfo));
    if count > 1 {
        title = format!("{title}({number}/{count}) ");
    }
    f.render_widget(
        Paragraph::new(info)
            .wrap(Wrap { trim: true })
            .block(palette.block(false).title(title)),
        info_area,
    );

    let [audio_area, subtitle_area] = track_areas(tracks, audio_data.len(), subtitle_data.len());
    let focus = if locked {
        None
    } else {
        Some(app.track_focus.clone())
    };
    let panel = |name: Msg, focused: bool, rows: usize| {
        let mut title = format!(" {} · {rows} ", t(lang, name));
        if focused {
            title = format!("{title}[{}] ", t(lang, Msg::SpaceToToggle));
        }
        palette.block(focused).title(title)
    };
    let highlight = |focused: bool| {
        if focused {
            palette.selected()
        } else {
            Style::new()
        }
    };

    let audio_focused = focus == Some(TrackFocus::Audio);
    let mut audio_panel = panel(Msg::AudioTracks, audio_focused, audio_data.len());
    // Opus is only reachable if FFmpeg was built with libopus; saying so on the
    // panel beats letting the encode fail an hour later.
    if !app.opus_deps && audio_data.iter().any(|row| row.opus_kbps.is_some()) {
        audio_panel = audio_panel.title_bottom(Line::styled(
            format!(
                " {} {} ",
                palette.icon(Icon::Warning),
                t(lang, Msg::OpusUnavailable)
            ),
            Style::new().fg(palette.warning),
        ));
    }
    let subtitle_focused = focus == Some(TrackFocus::Subtitle);
    let subtitle_panel = panel(Msg::SubtitleTracks, subtitle_focused, subtitle_data.len());

    let cursor = app.audio_cursor;
    app.audio_list_state.select(Some(cursor));
    dashboard::rows(
        f,
        audio_area,
        audio_panel,
        highlight(audio_focused),
        &mut app.audio_list_state,
        audio_data.len(),
        |i, width| {
            let cursor = audio_focused && i == cursor;
            create_audio_track_item(palette, &audio_data[i], cursor, lang, width)
        },
    );
    let cursor = app.subtitle_cursor;
    app.subtitle_list_state.select(Some(cursor));
    dashboard::rows(
        f,
        subtitle_area,
        subtitle_panel,
        highlight(subtitle_focused),
        &mut app.subtitle_list_state,
        subtitle_data.len(),
        |i, width| {
            let cursor = subtitle_focused && i == cursor;
            create_subtitle_track_item(palette, &subtitle_data[i], cursor, lang, width)
        },
    );

    let label = t(lang, Msg::Continue);
    let button_text = if focus == Some(TrackFocus::Confirm) {
        Span::styled(format!("> [ {label} ]"), palette.selected())
    } else {
        Span::styled(format!("  [ {label} ]"), Style::new().fg(palette.accent))
    };
    f.render_widget(Line::from(button_text).centered(), button);
}

/// Side by side when both panels fit their rows. Stacked panels share the
/// height by need, and each keeps at least one row.
fn track_areas(area: Rect, audio: usize, subtitles: usize) -> [Rect; 2] {
    if area.width >= 118 {
        return Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .spacing(1)
            .areas(area);
    }
    let need = |rows: usize| u16::try_from(rows + 2).unwrap_or(u16::MAX).max(3);
    let subtitle_rows = need(subtitles).min((area.height / 2).max(3));
    let audio_rows = need(audio).min(area.height.saturating_sub(subtitle_rows));
    Layout::vertical([Constraint::Length(audio_rows), Constraint::Fill(1)]).areas(area)
}

/// The open job's place among the jobs whose tracks can still change.
fn file_position(app: &App) -> (usize, usize) {
    let configurable = |jobs: usize| {
        (0..jobs)
            .filter(|&index| app.is_track_configurable(index))
            .count()
            .max(1)
    };
    (
        configurable(app.queue.config_job_index + 1),
        configurable(app.queue.jobs.len()),
    )
}

/// Actions listed only in the help, so that the footer stays short. The
/// focused panel names Space itself.
const HELP_ONLY: [&str; 7] = ["Space", "r", "a", "s", "o", "O", "d"];

/// Only actions that change something for this job and focus are listed.
pub(super) fn track_keys(app: &App) -> Vec<(&'static str, Msg)> {
    let mut keys = Vec::new();
    let Some(job) = app.current_config_job() else {
        return vec![("Esc", Msg::Back), ("q", Msg::Quit)];
    };
    let locked = !app.is_track_configurable(app.queue.config_job_index);
    let (audio, subtitles) = (job.audio_tracks.len(), job.subtitle_tracks.len());
    if !locked {
        if audio + subtitles > 0 {
            keys.push(("Tab", Msg::SwitchPanel));
        }
        if app.track_focus != TrackFocus::Confirm {
            keys.extend([("↑↓", Msg::Navigate), ("Space", Msg::Toggle)]);
        }
        if !app.configures_experimental() {
            keys.push(("r", Msg::SwitchMode));
        }
        if audio > 0 {
            keys.push(("a", Msg::AllAudio));
        }
        if subtitles > 0 {
            keys.push(("s", Msg::AllSubs));
        }
        if app.track_focus == TrackFocus::Audio {
            keys.push(("o", Msg::ToOpus));
        }
        if audio > 0 {
            keys.push(("O", Msg::AllOpus));
        }
        if job
            .metadata
            .as_ref()
            .is_some_and(|m| m.hdr_type == HdrType::DolbyVision)
            && !job.remux_only
            && !app.configures_experimental()
        {
            keys.push(("d", Msg::DvModeHelp));
        }
    }
    let others = file_position(app).1 > 1;
    if others || locked {
        keys.push(("←→", Msg::SwitchFile));
    }
    if !locked {
        keys.push(("Enter", Msg::Continue));
        if !app.other_waiting_jobs().is_empty() {
            keys.push(("A", Msg::ApplyRemaining));
        }
    }
    keys.extend([("Esc", Msg::Back), ("q", Msg::Quit)]);
    keys
}

/// The dynamic range, with the profile and chosen conversion for Dolby Vision.
/// H.266 always converts, to the range of the base layer.
fn hdr_display(job: &EncodingJob, codec: VideoCodec, lang: Language) -> String {
    let Some(meta) = job.metadata.as_ref() else {
        return t(lang, Msg::Unknown).to_string();
    };
    if meta.hdr_type != HdrType::DolbyVision {
        return job.hdr_string().to_string();
    }
    let profile = meta.dv_profile.map_or_default(|p| format!(" P{p}"));
    let plus = if meta.hdr10_plus { " + HDR10+" } else { "" };
    let mode = match job.dv_mode {
        Some(_) if codec == VideoCodec::Vvc && meta.dv_bl_compat == Some(4) => " (→ HLG)".into(),
        Some(DvMode::KeepDolbyVision) => format!(" ({})", t(lang, Msg::DvKeptTag)),
        Some(DvMode::ToHdr10) => format!(" ({})", t(lang, Msg::DvConvertedTag)),
        None => String::new(),
    };
    format!("Dolby Vision{profile}{plus}{mode}")
}

fn info_lines(app: &App, job: &EncodingJob, locked: bool, width: usize) -> Vec<Line<'static>> {
    let palette = app.palette;
    let lang = app.config.language;
    let label = |msg: Msg| {
        Span::styled(
            format!("{}: ", t(lang, msg)),
            Style::new().fg(palette.muted),
        )
    };
    let file = label(Msg::FileLabel);
    let name = dashboard::filename(&job.filename(), width.saturating_sub(file.width()));

    let resolution = if job.metadata.is_some() {
        job.resolution_string()
    } else {
        t(lang, Msg::Unknown).to_string()
    };
    let codec = job.codec(app.session.live_codec);
    let hdr = job.hdr_string();
    let hdr_color = match hdr {
        "HDR10" | "HDR10+" => palette.warning,
        "HLG" => palette.success,
        s if s.starts_with("Dolby Vision") => palette.accent,
        _ => palette.text,
    };
    let (mode, mode_color) = if job.remux_only {
        (Msg::RemuxOnly, palette.success)
    } else {
        (Msg::EncodeVideo, palette.warning)
    };
    let mut output = Line::from(vec![
        label(Msg::ModeLabel),
        Span::styled(t(lang, mode), palette.heading().fg(mode_color)),
        Span::raw("  "),
        label(Msg::OutputFileLabel),
    ]);
    let output_name = job
        .output_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map_or_else(
            || t(lang, Msg::Unknown).to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
    let room = width.saturating_sub(output.width());
    output.push_span(Span::styled(
        dashboard::filename(&output_name, room),
        Style::new().fg(palette.accent),
    ));
    let mut lines = vec![
        Line::from(vec![file, Span::styled(name, palette.heading())]),
        Line::from(vec![
            label(Msg::ResolutionLabel),
            Span::raw(resolution),
            Span::raw("  "),
            label(Msg::TypeLabel),
            Span::styled(hdr_display(job, codec, lang), Style::new().fg(hdr_color)),
        ]),
        output,
    ];
    let no_audio = !job.audio_tracks.is_empty() && job.track_selection.audio_indices.is_empty();
    let drops_hdr10_plus = !job.remux_only && job.metadata.as_ref().is_some_and(|m| m.hdr10_plus);
    let refused = job
        .metadata
        .as_ref()
        .is_some_and(|source| !codec.accepts_source(source, job.temporary, job.remux_only));
    let dolby = job
        .metadata
        .as_ref()
        .filter(|source| codec == VideoCodec::Vvc && source.hdr_type == HdrType::DolbyVision)
        .filter(|_| !locked && !refused);
    let tone_maps = dolby.is_some_and(|source| source.dv_profile == Some(5));
    for (_, warning) in [
        (codec == VideoCodec::Vvc, Msg::VvcNotice),
        (codec == VideoCodec::Av2, Msg::Av2Notice),
        (!locked && refused, codec.source_error()),
        (tone_maps, Msg::VvcDolbyVisionToneMapped),
        (dolby.is_some() && !tone_maps, Msg::VvcDolbyVisionDropped),
        (locked, Msg::TracksLocked),
        (!locked && no_audio, Msg::NoAudioSelected),
        (!locked && drops_hdr10_plus, Msg::Hdr10PlusDroppedHint),
    ]
    .into_iter()
    .filter(|(applies, _)| *applies)
    {
        lines.push(Line::styled(
            format!("{} {}", palette.icon(Icon::Warning), t(lang, warning)),
            Style::new().fg(palette.warning),
        ));
    }
    lines
}

/// One row of the audio panel, already resolved against the audio settings.
struct AudioRow {
    name: String,
    bitrate: String,
    sample_rate: String,
    selected: bool,
    marked_opus: bool,
    opus_kbps: Option<u32>,
}

fn create_audio_track_item(
    palette: Palette,
    row: &AudioRow,
    is_cursor: bool,
    lang: Language,
    width: u16,
) -> ListItem<'static> {
    let checkbox = match (row.selected, row.opus_kbps) {
        (false, _) => "[ ]",
        (true, None) => "[x]",
        (true, Some(_)) => "[~]",
    };
    let prefix = format!("{} {checkbox} ", if is_cursor { ">" } else { " " });
    let mut info = match row.opus_kbps {
        Some(kbps) => format!(" → OPUS {kbps}k"),
        None if row.marked_opus && row.selected => format!(" ({})", t(lang, Msg::AlreadyOpus)),
        None => String::new(),
    };
    // The conversion target stays; source details yield to the track name.
    let full = format!("{info} ({}, {})", row.bitrate, row.sample_rate);
    let used = Span::raw(&prefix).width() + Span::raw(&full).width();
    if used + Span::raw(&row.name).width().min(28) < usize::from(width) {
        info = full;
    }

    let style = if row.opus_kbps.is_some() {
        Style::default().fg(palette.accent)
    } else if row.selected {
        Style::default().fg(palette.success)
    } else {
        Style::default().fg(palette.muted)
    };

    ListItem::new(dashboard::file_row(&prefix, &row.name, &info, width)).style(style)
}

/// One row of the subtitle panel, already resolved against the output container.
struct SubtitleRow {
    name: String,
    forced: bool,
    selected: bool,
    /// The output container cannot hold this track.
    dropped: bool,
}

fn create_subtitle_track_item(
    palette: Palette,
    row: &SubtitleRow,
    is_cursor: bool,
    lang: Language,
    width: u16,
) -> ListItem<'static> {
    let checkbox = if row.selected { "[x]" } else { "[ ]" };
    let prefix = format!("{} {checkbox} ", if is_cursor { ">" } else { " " });
    let mut info = String::new();
    if row.forced {
        info = format!(" [{}]", t(lang, Msg::ForcedTag));
    }
    if row.selected && row.dropped {
        let room = usize::from(width).saturating_sub(26 + Span::raw(&info).width());
        let tag = format!(
            " {} {}",
            palette.icon(Icon::Warning),
            t(lang, Msg::SubtitleNotIncluded)
        );
        info.push_str(&truncate_end(&tag, room));
    }

    let style = if row.selected && row.dropped {
        Style::default().fg(palette.warning)
    } else if row.selected {
        Style::default().fg(palette.success)
    } else {
        Style::default().fg(palette.muted)
    };

    ListItem::new(dashboard::file_row(&prefix, &row.name, &info, width)).style(style)
}
