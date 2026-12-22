use super::icons::Icon;
use super::{common::wrapped_rows, dashboard};
use crate::app::App;
use crate::i18n::{Msg, t};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Padding, Paragraph, Wrap},
};

/// Modal asking how a Dolby Vision source should be converted:
/// keep the DV metadata (AV1 profile 10) or produce true HDR10.
#[allow(clippy::too_many_lines)]
pub fn render_dv_dialog(f: &mut Frame, app: &App) {
    let palette = app.palette;
    let (Some(selected), Some(job)) = (app.dv_dialog, app.current_config_job()) else {
        return;
    };
    let lang = app.config.language;
    let dv_profile = job.metadata.as_ref().and_then(|m| m.dv_profile);
    let is_p5 = dv_profile == Some(5);
    let recommended = usize::from(is_p5);

    let width = f.area().width.saturating_sub(4).min(84);
    let text_width = width.saturating_sub(4);
    let profile = dv_profile.map_or_default(|p| format!("  [P{p}]"));
    let name = dashboard::filename(
        &job.filename(),
        usize::from(text_width).saturating_sub(profile.len()),
    );
    let mut lines = vec![
        Line::styled(format!("{name}{profile}"), palette.heading()),
        Line::raw(t(lang, Msg::DvDialogPrompt)),
    ];
    for (i, (label, desc)) in [
        (Msg::DvOptionKeep, Msg::DvOptionKeepDesc),
        (Msg::DvOptionHdr10, Msg::DvOptionHdr10Desc),
    ]
    .into_iter()
    .enumerate()
    {
        let chosen = selected == i;
        let mut option = Line::from(Span::styled(
            format!(
                "{} {}. {} ",
                if chosen { ">" } else { " " },
                i + 1,
                t(lang, label)
            ),
            if chosen {
                palette.selected()
            } else {
                Style::new()
            },
        ));
        if recommended == i {
            option.push_span(Span::styled(
                format!(
                    " {} {}",
                    palette.icon(Icon::Success),
                    t(lang, Msg::DvRecommended)
                ),
                Style::new().fg(palette.success),
            ));
        }
        lines.extend([
            Line::default(),
            option,
            Line::styled(t(lang, desc), Style::new().fg(palette.muted)),
        ]);
    }
    if is_p5 {
        lines.extend([
            Line::default(),
            Line::styled(
                format!(
                    "{} {}",
                    palette.icon(Icon::Warning),
                    t(lang, Msg::DvP5Warning)
                ),
                Style::new().fg(palette.warning),
            ),
        ]);
    }

    // Esc only falls back to the recommendation when nothing was chosen before.
    let esc = if job.dv_mode.is_some() {
        Msg::Back
    } else {
        Msg::UseRecommended
    };
    let help = dashboard::shortcuts(
        app,
        text_width,
        &dashboard::usable(
            app,
            &[
                ("↑↓", Msg::Navigate),
                ("1-2", Msg::Select),
                ("Enter", Msg::Confirm),
                ("Esc", esc),
                ("q", Msg::Quit),
            ],
        ),
    );
    let help_rows = u16::try_from(help.len()).unwrap_or_default();
    let text_rows: u16 = lines
        .iter()
        .map(|line| wrapped_rows(&line.to_string(), text_width).max(1))
        .sum();
    let panel = palette
        .block(true)
        .padding(Padding::horizontal(1))
        .title(format!(" {} ", t(lang, Msg::DvDialogTitle)))
        .title_style(palette.heading());
    let inner = dashboard::dialog(f, panel, width, text_rows + 1 + help_rows);
    let [text, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(help_rows)]).areas(inner);
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), text);
    f.render_widget(Paragraph::new(help), footer);
}
