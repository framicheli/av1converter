//! Settings has two owners: the TUI saves appearance, the daemon saves jobs' settings.

use super::{App, AppConfig, Appearance, ClientError, ClientRequest, Value};
use crate::i18n::{Msg, t};
use crate::ui::config_screen::visible_config_items;

/// Slow enough to change few cells per second over SSH.
const MOTION_STEP_MS: u128 = 250;

/// There is no request ID on a settings reply. Allow one submission at a time.
pub(super) struct PendingSave {
    submitted: AppConfig,
    custom_presets: Option<crate::config::EncodingPresetsConfig>,
    pub(super) appearance_saved: bool,
    discarded: bool,
}

impl App {
    pub(super) fn load_appearance(&mut self) {
        match Appearance::load() {
            Ok(saved) => {
                self.appearance.clone_from(&saved);
                self.saved_appearance = saved;
                self.apply_appearance();
            }
            Err(error) => {
                tracing::warn!("Could not load appearance.toml: {error}");
                let warning = t(self.config.language, Msg::AppearanceLoadFailed);
                let message = self.message.as_ref().map_or_else(
                    || warning.to_owned(),
                    |previous| format!("{previous} {warning}"),
                );
                self.set_message(&message);
            }
        }
    }

    /// Resolve the draft for drawing. The next [`Self::animate`] restarts motion.
    fn apply_appearance(&mut self) {
        self.palette = self.appearance.theme.palette(self.color_depth);
        self.palette.icons = self.appearance.icons;
        self.palette.borders = self.appearance.borders;
    }

    /// Change the local draft and show it at once, without saving.
    pub fn preview_appearance(&mut self, change: impl FnOnce(&mut Appearance)) {
        change(&mut self.appearance);
        self.apply_appearance();
        if self.message_kind == super::MessageKind::Success {
            self.clear_message();
        }
    }

    /// Choose the animation step for the next regular redraw. A stale snapshot
    /// stays still because its work may no longer be running.
    pub fn animate(&mut self, elapsed: std::time::Duration) {
        let moving = self.appearance.motion && !self.daemon_blocked();
        self.palette.frame = moving
            .then(|| usize::try_from(elapsed.as_millis() / MOTION_STEP_MS % 4).unwrap_or_default());
    }

    /// Combined dirtiness is for navigation only, not for gating daemon replies.
    pub fn config_is_dirty(&self) -> bool {
        self.saved_config != self.config || self.saved_appearance != self.appearance
    }

    pub fn discard_settings(&mut self) {
        if let Some(pending) = &mut self.pending_settings {
            pending.discarded = true;
        }
        self.config.clone_from(&self.saved_config);
        self.custom_presets.clone_from(&self.saved_custom_presets);
        self.appearance.clone_from(&self.saved_appearance);
        self.apply_appearance();
    }

    /// A preview must not suppress the `SettingsGet` sent when opening Settings.
    pub(super) fn load_daemon_settings(&mut self, settings: Value) {
        if self.config != self.saved_config
            || self.pending_settings.is_some()
            || self.config_edit_buffer.is_some()
        {
            return;
        }
        if let Ok(config) = serde_json::from_value::<AppConfig>(settings) {
            self.config.clone_from(&config);
            self.saved_config = config;
            self.clamp_settings_cursor();
        }
    }

    pub fn clamp_settings_cursor(&mut self) {
        let last = visible_config_items(&self.config).len().saturating_sub(1);
        self.config_selected = self.config_selected.min(last);
    }

    pub(super) fn finish_settings_save(&mut self, result: Result<Value, ClientError>) {
        let Some(pending) = self.pending_settings.take() else {
            return;
        };
        let response = result.and_then(|body| {
            let warning = body["_warning"].as_str().map(str::to_owned);
            serde_json::from_value::<AppConfig>(body)
                .map(|config| (config, warning))
                .map_err(|error| ClientError::BadResponse(error.to_string()))
        });
        let (saved, warning) = match response {
            Ok(reply) => reply,
            Err(error) => {
                let lang = self.config.language;
                let reason = match error {
                    ClientError::Http { status, error } => {
                        if status == 401 {
                            self.session.token_rejected = true;
                        }
                        error
                    }
                    other => {
                        t(lang, Msg::DaemonRequestFailed).replace("{error}", &other.to_string())
                    }
                };
                let message = if pending.appearance_saved {
                    t(lang, Msg::AppearanceOnlySaved).replace("{error}", &reason)
                } else {
                    reason
                };
                self.set_timed_error(&message, 6);
                return;
            }
        };
        if pending.discarded {
            self.custom_presets.clone_from(&pending.custom_presets);
        }
        self.saved_custom_presets = pending.custom_presets;
        // A later edit must not be overwritten by the daemon's normalized copy,
        // nor the rows change under a value being typed.
        if self.config == pending.submitted
            || (pending.discarded
                && self.config_edit_buffer.is_none()
                && self.config == self.saved_config)
        {
            self.config.clone_from(&saved);
            self.clamp_settings_cursor();
        } else if self.config.daemon.auth_token == pending.submitted.daemon.auth_token {
            self.config
                .daemon
                .auth_token
                .clone_from(&saved.daemon.auth_token);
        }
        self.saved_config = saved;
        if let Some(warning) = warning {
            self.set_timed_error(&warning, 6);
        } else if self.config_is_dirty() || self.config_edit_buffer.is_some() {
            self.set_timed_message(t(self.config.language, Msg::UnsavedChanges), 3);
        } else {
            self.set_timed_success(t(self.config.language, Msg::SavedExclaim), 3);
        }
    }
}

/// Save the local draft first. Never send a UI preference or a blank token.
pub fn save_config(app: &mut App) {
    let lang = app.config.language;
    if app.pending_settings.is_some() {
        app.set_timed_message(t(lang, Msg::SettingsSavePending), 3);
        return;
    }
    let appearance_saved = app.appearance != app.saved_appearance;
    if appearance_saved {
        if let Err(error) = app.appearance.save() {
            let message = t(lang, Msg::AppearanceSaveFailed).replace("{error}", &error.to_string());
            app.set_timed_error(&message, 6);
            return;
        }
        app.saved_appearance.clone_from(&app.appearance);
    }
    if app.config == app.saved_config {
        app.set_timed_success(t(lang, Msg::SavedExclaim), 3);
        return;
    }
    let mut body = serde_json::to_value(&app.config).unwrap_or_default();
    if app.config.daemon.auth_token.trim().is_empty()
        && let Some(daemon) = body.get_mut("daemon").and_then(|d| d.as_object_mut())
    {
        daemon.remove("auth_token");
    }
    app.pending_settings = Some(PendingSave {
        submitted: app.config.clone(),
        custom_presets: app.custom_presets.clone(),
        appearance_saved,
        discarded: false,
    });
    if app
        .session
        .requests
        .send(ClientRequest::SettingsSet(body))
        .is_err()
    {
        app.finish_settings_save(Err(ClientError::Unreachable(
            t(lang, Msg::DaemonUnreachableRetrying).to_owned(),
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::{attached_app, snapshot_with};
    use crate::app::{MessageKind, Screen};
    use crate::daemon::client::{ClientEvent, RequestKind};
    use crate::ui::theme::{ColorDepth, Theme};

    #[test]
    fn settings_fetch_and_reconnect_preserve_the_preview() {
        let (mut app, sent, events) = attached_app();
        app.navigate_to_configuration();
        app.color_depth = ColorDepth::TrueColor;
        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        let mut incoming = app.config.clone();
        incoming.output.suffix = "_from_daemon".into();
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsGet,
                result: Ok(serde_json::to_value(&incoming).unwrap()),
            })
            .unwrap();
        events
            .send(ClientEvent::Unreachable("offline".into()))
            .unwrap();
        app.process_client_events();
        assert_eq!(app.config, incoming);
        assert_eq!(app.saved_config, incoming);
        assert!(app.config_is_dirty());
        events.send(ClientEvent::Reachable).unwrap();
        let mut restarted = snapshot_with(200, false, &[]);
        restarted.instance = app.session.instance + 1;
        let mut stale = snapshot_with(100, false, &[]);
        stale.instance = restarted.instance;
        for snapshot in [restarted, stale] {
            events
                .send(ClientEvent::Snapshot(Box::new(snapshot)))
                .unwrap();
        }
        app.process_client_events();
        assert_eq!(app.current_screen, Screen::Configuration);
        assert_eq!(app.session.last_taken_ms, 200);
        assert_eq!(app.appearance.theme, Theme::Nord);
        assert_eq!(app.palette, Theme::Nord.palette(ColorDepth::TrueColor));
        assert!(
            sent.try_iter()
                .all(|request| !matches!(request, ClientRequest::SettingsSet(_)))
        );
        assert!(!Appearance::path().exists());
    }

    #[test]
    fn a_local_write_failure_blocks_the_daemon_save_and_keeps_both_drafts() {
        let (mut app, sent, _events) = attached_app();
        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        app.config.output.suffix = "_draft".into();
        std::fs::create_dir_all(Appearance::path()).unwrap();
        save_config(&mut app);
        assert!(sent.try_recv().is_err());
        assert_eq!(app.message_kind, MessageKind::Error);
        assert_ne!(app.appearance, app.saved_appearance);
        assert_ne!(app.config, app.saved_config);
        assert_eq!(app.appearance.theme, Theme::Nord);
        assert_eq!(app.config.output.suffix, "_draft");
    }

    #[test]
    fn a_refused_mixed_save_keeps_the_local_result_and_only_retries_daemon_settings() {
        let (mut app, sent, events) = attached_app();
        app.preview_appearance(|draft| draft.theme = Theme::Dracula);
        app.config.output.suffix = "_draft".into();
        save_config(&mut app);
        let ClientRequest::SettingsSet(body) = sent.try_recv().unwrap() else {
            panic!("expected a settings request")
        };
        assert!(body.get("theme").is_none());
        assert!(body.get("appearance").is_none());
        assert_eq!(Appearance::load().unwrap().theme, Theme::Dracula);
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsSet,
                result: Err(ClientError::Http {
                    status: 409,
                    error: "conflict".into(),
                }),
            })
            .unwrap();
        app.process_client_events();
        let expected =
            t(app.config.language, Msg::AppearanceOnlySaved).replace("{error}", "conflict");
        assert_eq!(app.message.as_deref(), Some(expected.as_str()));
        assert_eq!(app.appearance, app.saved_appearance);
        assert_ne!(app.config, app.saved_config);
        assert_eq!(app.config.output.suffix, "_draft");
        save_config(&mut app);
        assert_eq!(sent.try_recv().unwrap(), ClientRequest::SettingsSet(body));
    }

    #[test]
    fn token_rejection_reports_the_saved_local_half_too() {
        let (mut app, _sent, events) = attached_app();
        app.config.output.suffix = "_draft".into();
        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        save_config(&mut app);
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsSet,
                result: Err(ClientError::Http {
                    status: 401,
                    error: "unauthorized".into(),
                }),
            })
            .unwrap();
        app.process_client_events();
        let lang = app.config.language;
        let expected =
            t(lang, Msg::AppearanceOnlySaved).replace("{error}", t(lang, Msg::DaemonTokenRejected));
        assert_eq!(app.message.as_deref(), Some(expected.as_str()));
        assert!(app.daemon_blocked());
        assert_eq!(app.saved_appearance.theme, Theme::Nord);
        assert!(app.config_is_dirty());
    }

    #[test]
    fn a_delayed_save_reply_cannot_erase_newer_edits_or_report_them_saved() {
        let (mut app, sent, events) = attached_app();
        app.config.output.suffix = "_first".into();
        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        let submitted = app.config.clone();
        save_config(&mut app);
        app.config.output.suffix = "_second".into();
        app.preview_appearance(|draft| draft.theme = Theme::Gruvbox);
        save_config(&mut app);
        assert_eq!(sent.try_iter().count(), 1);
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsSet,
                result: Ok(serde_json::to_value(&submitted).unwrap()),
            })
            .unwrap();
        app.process_client_events();
        assert_eq!(app.config.output.suffix, "_second");
        assert_eq!(app.saved_config, submitted);
        assert_eq!(app.appearance.theme, Theme::Gruvbox);
        assert_eq!(app.saved_appearance.theme, Theme::Nord);
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::UnsavedChanges))
        );
        app.discard_settings();
        assert_eq!(app.config, submitted);
        assert_eq!(app.appearance.theme, Theme::Nord);
        assert!(!app.config_is_dirty());
    }

    #[test]
    fn discarding_during_a_save_does_not_resurrect_a_dirty_draft() {
        let (mut app, _sent, events) = attached_app();
        app.config.output.suffix = "_sent".into();
        let submitted = app.config.clone();
        save_config(&mut app);
        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        app.discard_settings();
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsSet,
                result: Ok(serde_json::to_value(&submitted).unwrap()),
            })
            .unwrap();
        app.process_client_events();
        assert_eq!(app.config, submitted);
        assert_eq!(app.appearance.theme, Theme::default());
        assert!(!app.config_is_dirty());
    }

    #[test]
    fn motion_follows_the_clock_only_while_enabled_and_connected() {
        use std::time::Duration;
        let (mut app, sent, events) = attached_app();
        let frame = |app: &mut App, ms| {
            app.animate(Duration::from_millis(ms));
            app.palette.frame
        };
        assert_eq!(frame(&mut app, 249), Some(0));
        assert_eq!(frame(&mut app, 250), Some(1));
        assert_eq!(frame(&mut app, 1000), Some(0));
        app.preview_appearance(|draft| draft.motion = false);
        assert_eq!(frame(&mut app, 250), None);
        assert!(app.config_is_dirty());
        app.discard_settings();
        assert_eq!(frame(&mut app, 250), Some(1));
        events
            .send(ClientEvent::Unreachable("offline".into()))
            .unwrap();
        app.process_client_events();
        assert_eq!(frame(&mut app, 250), None);
        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn icons_and_borders_preview_save_and_discard_without_daemon_writes() {
        use crate::ui::icons::{Borders, Icons};
        let (mut app, sent, _events) = attached_app();
        app.preview_appearance(|draft| {
            draft.icons = Icons::Ascii;
            draft.borders = Borders::Plain;
        });
        assert_eq!(app.palette.icons, Icons::Ascii);
        assert_eq!(app.palette.borders, Borders::Plain);
        save_config(&mut app);
        assert!(!app.config_is_dirty());
        assert_eq!(Appearance::load().unwrap(), app.appearance);
        app.preview_appearance(|draft| draft.icons = Icons::NerdFont);
        app.discard_settings();
        assert_eq!(app.palette.icons, Icons::Ascii);
        assert!(sent.try_recv().is_err());
        let (reopened, _, _) = attached_app();
        assert_eq!(reopened.palette.icons, Icons::Ascii);
        assert_eq!(reopened.palette.borders, Borders::Plain);
    }

    #[test]
    fn startup_warns_about_an_unknown_theme_without_overwriting_it() {
        let path = Appearance::path();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let broken = "theme = 'unknown'";
        std::fs::write(&path, broken).unwrap();
        let (app, _, _) = attached_app();
        assert_eq!(app.appearance.theme, Theme::default());
        assert!(
            app.message
                .unwrap()
                .contains(t(app.config.language, Msg::AppearanceLoadFailed))
        );
        assert_eq!(std::fs::read_to_string(path).unwrap(), broken);
    }
}
