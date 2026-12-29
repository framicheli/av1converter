use super::{common::wrapped_rows, dashboard};
use crate::app::{App, ConfirmAction};
use crate::i18n::{Msg, t};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Padding, Paragraph, Wrap},
};

/// The title and the whole question, wrapped later to `text_width`.
fn question(app: &App, action: ConfirmAction, text_width: u16) -> (Msg, String) {
    let lang = app.config.language;
    let (title, message) = match action {
        ConfirmAction::CancelEncoding => (Msg::CancelEncodingTitle, Msg::CancelEncodingPrompt),
        ConfirmAction::CancelDisc => (Msg::CancelDiscTitle, Msg::CancelDiscPrompt),
        ConfirmAction::ExitApp => (
            Msg::ExitAppTitle,
            match (app.unsaved_settings(), app.unconfirmed_choices()) {
                (true, true) => Msg::ExitAppAllPrompt,
                (true, false) => Msg::ExitAppUnsavedPrompt,
                _ => Msg::ExitAppPrompt,
            },
        ),
        ConfirmAction::DiscardConfigChanges => (Msg::DiscardConfigTitle, Msg::DiscardConfigPrompt),
        ConfirmAction::CancelAnalysis => (Msg::CancelAnalysisTitle, Msg::CancelAnalysisPrompt),
        ConfirmAction::NewConversion => (Msg::NewConversion, Msg::FinishResetPrompt),
        ConfirmAction::ClearFinishedRips => (Msg::ClearFinished, Msg::ClearFinishedRipPrompt),
        ConfirmAction::SkipFile(_) => (Msg::SkipFile, Msg::SkipFilePrompt),
        ConfirmAction::ApplyToRemaining(_) => (Msg::ApplyRemaining, Msg::ApplyRemainingPrompt),
        ConfirmAction::RemoveRip(_) => (Msg::RemoveFromQueue, Msg::RemoveRipPrompt),
    };

    let mut message = t(lang, message).to_owned();
    match action {
        ConfirmAction::SkipFile(_) => {
            let job = app.queue.jobs.get(app.queue.current_job_index);
            // The punctuation around the name stays on its row.
            let room = usize::from(text_width).saturating_sub(4);
            let name = job.map(|job| dashboard::filename(&job.filename(), room));
            message = message.replace("{file}", &name.unwrap_or_default());
        }
        ConfirmAction::ApplyToRemaining(_) => {
            let others = app.other_waiting_jobs();
            message = message.replace("{n}", &others.len().to_string());
            let differing = app
                .current_config_job()
                .map_or(0, |open| crate::app::differing_layouts(open, &others));
            if differing > 0 {
                let warning = t(lang, Msg::ApplyRemainingDiffers);
                message = format!(
                    "{message} {}",
                    warning.replace("{m}", &differing.to_string())
                );
            }
        }
        _ => {}
    }
    (title, message)
}

pub fn render_confirm_dialog(f: &mut Frame, app: &App) {
    let palette = app.palette;
    let Some((action, selected)) = app.confirm_dialog else {
        return;
    };

    let lang = app.config.language;
    let width = match f.area().width {
        narrow @ ..50 => narrow,
        wide => (wide - 4).min(72),
    };
    let text_width = width.saturating_sub(4);
    let (title, message) = question(app, action, text_width);
    let warning = Style::new().fg(palette.warning);
    let panel = palette
        .block(false)
        .border_style(warning)
        .title(format!(" {} ", t(lang, title)))
        .title_style(warning.add_modifier(Modifier::BOLD));

    if f.area().height < 7 {
        let controls = Line::from(vec![
            Span::styled("y", Style::new().fg(palette.danger)),
            Span::raw(format!(" {}  ", t(lang, Msg::Yes))),
            Span::styled("n", Style::new().fg(palette.success)),
            Span::raw(format!(" {}", t(lang, Msg::No))),
        ]);
        let inner = dashboard::dialog(f, panel, f.area().width, f.area().height);
        f.render_widget(controls.centered(), inner);
        return;
    }

    // Quitting and discarding a draft send nothing, so they work while disconnected.
    let mut keys = vec![
        ("←→", Msg::Navigate),
        ("Enter", Msg::Confirm),
        ("Esc", Msg::No),
    ];
    if !matches!(
        action,
        ConfirmAction::ExitApp | ConfirmAction::DiscardConfigChanges
    ) {
        keys = dashboard::usable(app, &keys);
    }
    let help = dashboard::shortcuts(app, text_width, &keys);
    let help_rows = u16::try_from(help.len()).unwrap_or_default();
    let text_rows = wrapped_rows(&message, text_width);
    let inner = dashboard::dialog(
        f,
        panel.padding(Padding::horizontal(1)),
        width,
        text_rows + help_rows + 4,
    );
    // On a short frame the spacing and key hints yield to the prompt and buttons.
    let spare = inner.height.saturating_sub(text_rows + 1);
    let help_rows = if spare >= help_rows { help_rows } else { 0 };
    let gap = u16::from(spare >= help_rows + 3);
    let [_, text, _, buttons, _, footer] = Layout::vertical([
        Constraint::Length(gap),
        Constraint::Fill(1),
        Constraint::Length(gap),
        Constraint::Length(1),
        Constraint::Length(gap),
        Constraint::Length(help_rows),
    ])
    .areas(inner);
    f.render_widget(
        Paragraph::new(message).centered().wrap(Wrap { trim: true }),
        text,
    );
    // Brackets mark the default without relying on color or reverse video.
    let button = |label, chosen: bool, color| {
        let label = t(lang, label);
        if chosen {
            Span::styled(format!("[ {label} ]"), palette.selected_on(color))
        } else {
            Span::styled(format!("  {label}  "), Style::new().fg(color))
        }
    };
    let choices = Line::from(vec![
        button(Msg::Yes, selected, palette.danger),
        Span::raw("  "),
        button(Msg::No, !selected, palette.success),
    ]);
    f.render_widget(choices.centered(), buttons);
    f.render_widget(Paragraph::new(help), footer);
}

#[cfg(test)]
mod tests {
    use super::render_confirm_dialog;
    use crate::app::ConfirmAction;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn quitting_with_unsaved_settings_says_so() {
        let mut app = crate::app::tests::empty_app();
        app.config.language = crate::i18n::Language::English;
        app.navigate_to_configuration();
        app.config.quality.vmaf_enabled = !app.config.quality.vmaf_enabled;
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));

        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        terminal.draw(|f| render_confirm_dialog(f, &app)).unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();

        assert!(screen.contains("Unsaved settings"));
    }

    #[test]
    fn quitting_while_attached_does_not_warn_about_local_work_or_rips() {
        let (mut app, _sent, _events) = crate::app::tests::attached_app();
        app.config.language = crate::i18n::Language::English;
        app.encoding_active = true;
        app.queue.jobs[0].temporary = true;
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));

        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        terminal.draw(|f| render_confirm_dialog(f, &app)).unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();

        assert!(screen.contains("you have not confirmed will be lost"));
        assert!(!screen.contains("Active work"));
        assert!(!screen.contains("Ripped titles"));
    }
}
