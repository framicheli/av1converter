//! Per-user TUI preferences. Never part of the daemon's settings payload.

use super::AppConfig;
use crate::error::AppError;
use crate::ui::icons::{Borders, Icons};
use crate::ui::theme::Theme;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: Theme,
    pub icons: Icons,
    pub borders: Borders,
    /// Animate work that reports no percentage.
    pub motion: bool,
    /// Keep fields written by a newer client when changing a known setting.
    #[serde(flatten)]
    extra: toml::Table,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            icons: Icons::default(),
            borders: Borders::default(),
            motion: true,
            extra: toml::Table::new(),
        }
    }
}

impl Appearance {
    pub fn path() -> PathBuf {
        AppConfig::config_path().with_file_name("appearance.toml")
    }

    pub fn load() -> Result<Self, AppError> {
        match std::fs::read_to_string(Self::path()) {
            Ok(text) => Ok(toml::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(AppError::Config(e.to_string())),
        }
    }

    pub fn save(&self) -> Result<(), AppError> {
        let path = Self::path();
        AppConfig::ensure_config_dir(&path)?;
        let mut current = if let Ok(saved) = Self::load() {
            saved
        } else {
            AppConfig::backup_unreadable(&path)?;
            self.clone()
        };
        let extra = std::mem::take(&mut current.extra);
        current = Self {
            extra,
            ..self.clone()
        };
        AppConfig::write_private_toml(&path, &current, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_round_trips_without_creating_daemon_settings() {
        assert_eq!(Appearance::load().unwrap(), Appearance::default());
        assert!(!Appearance::path().exists());
        for theme in Theme::ALL {
            let draft = Appearance {
                theme,
                ..Appearance::default()
            };
            draft.save().unwrap();
            assert_eq!(Appearance::load().unwrap(), draft);
        }
        assert!(!AppConfig::config_path().exists());
        let path = Appearance::path();
        std::fs::write(&path, "future_option = true\n").unwrap();
        let mut draft = Appearance::load().unwrap();
        assert_eq!(draft.theme, Theme::default());
        draft.theme = Theme::Nord;
        draft.save().unwrap();
        assert_eq!(
            Appearance::load().unwrap().extra["future_option"].as_bool(),
            Some(true)
        );
    }

    #[test]
    fn every_icon_border_and_motion_choice_round_trips() {
        for icons in Icons::ALL {
            for borders in [Borders::Rounded, Borders::Plain] {
                for motion in [true, false] {
                    let draft = Appearance {
                        icons,
                        borders,
                        motion,
                        ..Appearance::default()
                    };
                    draft.save().unwrap();
                    assert_eq!(Appearance::load().unwrap(), draft);
                }
            }
        }
    }

    #[test]
    fn a_theme_only_file_uses_the_defaults_for_newer_preferences() {
        let path = Appearance::path();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "theme = 'nord'\n").unwrap();
        let loaded = Appearance::load().unwrap();
        assert_eq!(loaded.theme, Theme::Nord);
        assert_eq!(loaded.icons, Icons::Unicode);
        assert_eq!(loaded.borders, Borders::Rounded);
        assert!(loaded.motion);
    }

    #[test]
    fn old_daemon_config_is_unchanged_by_a_theme_save() {
        let path = AppConfig::config_path();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let existing = "# user settings\n[output]\nsuffix = '_custom'\n";
        std::fs::write(&path, existing).unwrap();
        let mut appearance = Appearance::load().unwrap();
        assert_eq!(appearance.theme, Theme::TokyoNight);
        appearance.theme = Theme::CatppuccinMocha;
        appearance.save().unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), existing);
        assert_eq!(
            std::fs::read_to_string(Appearance::path()).unwrap().trim(),
            "theme = \"catppuccin-mocha\"\nicons = \"unicode\"\nborders = \"rounded\"\nmotion = true"
        );
    }

    #[test]
    fn invalid_or_unknown_themes_are_preserved_before_replacement() {
        let path = Appearance::path();
        let dir = path.parent().unwrap();
        std::fs::create_dir_all(dir).unwrap();
        for broken in [
            "theme = [",
            "theme = 'moonlight'",
            "icons = 'emoji'",
            "borders = 'double'",
            "motion = 'slow'",
        ] {
            std::fs::write(&path, broken).unwrap();
            assert!(Appearance::load().is_err());
            Appearance::default().save().unwrap();
            assert_eq!(Appearance::load().unwrap(), Appearance::default());
            assert!(std::fs::read_dir(dir).unwrap().flatten().any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("appearance.toml.unreadable-")
                    && std::fs::read_to_string(entry.path()).unwrap() == broken
            }));
        }
    }
}
