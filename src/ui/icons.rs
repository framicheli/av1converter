//! Every status and file symbol, in each selectable icon set.

use super::theme::Palette;
use ratatui::{buffer::Buffer, widgets::BorderType};
use serde::{Deserialize, Serialize};

/// Nerd Font needs a patched terminal font, so it is only ever chosen by the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Icons {
    #[default]
    Unicode,
    Ascii,
    NerdFont,
}

impl Icons {
    pub const ALL: [Self; 3] = [Self::Unicode, Self::Ascii, Self::NerdFont];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Unicode => "Unicode",
            Self::Ascii => "ASCII",
            Self::NerdFont => "Nerd Font",
        }
    }

    pub fn cycle(self, forward: bool) -> Self {
        let step = if forward { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(self as usize + step) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Borders {
    #[default]
    Rounded,
    Plain,
}

impl Borders {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Rounded => Self::Plain,
            Self::Plain => Self::Rounded,
        }
    }

    pub const fn border_type(self) -> BorderType {
        match self {
            Self::Rounded => BorderType::Rounded,
            Self::Plain => BorderType::Plain,
        }
    }
}

/// One terminal cell each. Callers add a text label and a trailing space, which
/// also leaves room for Nerd Font symbols drawn wider than their cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Waiting,
    Busy,
    Configure,
    Ready,
    Encoding,
    Searching,
    Ripping,
    Verifying,
    Success,
    Warning,
    Skipped,
    Error,
    Connection,
    ParentFolder,
    Folder,
    Video,
    Disc,
    EmptyDrive,
}

impl Icon {
    const fn glyphs(self) -> [&'static str; 3] {
        match self {
            Self::Waiting => ["○", ".", "\u{f017}"],
            Self::Busy => ["◐", "~", "\u{f110}"],
            Self::Configure => ["◑", "?", "\u{f1de}"],
            Self::Ready => ["●", "*", "\u{f111}"],
            Self::Encoding => ["▶", "#", "\u{f04b}"],
            Self::Searching => ["◇", "%", "\u{f002}"],
            Self::Ripping => ["⟳", "@", "\u{f021}"],
            Self::Verifying => ["◈", "=", "\u{f132}"],
            Self::Success => ["✓", "+", "\u{f00c}"],
            Self::Warning => ["⚠", "!", "\u{f071}"],
            Self::Skipped => ["⊘", "-", "\u{f05e}"],
            Self::Error => ["✗", "x", "\u{f00d}"],
            Self::Connection => ["●", "*", "\u{f1e6}"],
            Self::ParentFolder => ["↑", "^", "\u{f148}"],
            Self::Folder => ["▶", "/", "\u{f07b}"],
            Self::Video => ["▷", ":", "\u{f1c8}"],
            Self::Disc => ["◉", "o", "\u{f192}"],
            Self::EmptyDrive => ["○", ".", "\u{f10c}"],
        }
    }
}

const SPINNER: [&str; 4] = ["◐", "◓", "◑", "◒"];
const ASCII_SPINNER: [&str; 4] = ["|", "/", "-", "\\"];

impl Palette {
    pub fn icon(self, icon: Icon) -> &'static str {
        icon.glyphs()[self.icons as usize]
    }

    /// The symbol of work that reports no percentage: animated, or `icon` when still.
    pub fn busy(self, icon: Icon) -> &'static str {
        let frames = if self.icons == Icons::Ascii {
            ASCII_SPINNER
        } else {
            SPINNER
        };
        self.frame
            .map_or_else(|| self.icon(icon), |frame| frames[frame % frames.len()])
    }
}

/// Replace borders, bars and punctuation cell for cell after an ASCII frame is
/// drawn. Letters in names and translations are left alone.
pub fn use_ascii_decoration(buffer: &mut Buffer) {
    for cell in &mut buffer.content {
        let ascii = match cell.symbol() {
            "─" | "—" | "–" | "·" => '-',
            "│" => '|',
            "┌" | "┐" | "└" | "┘" | "╭" | "╮" | "╰" | "╯" => '+',
            "█" => '#',
            "…" => '~',
            "•" => '*',
            "×" => 'x',
            "’" => '\'',
            "←" => '<',
            "→" => '>',
            "\u{a0}" => ' ',
            "↑" => '^',
            "↓" => 'v',
            _ => continue,
        };
        cell.set_char(ascii);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{ColorDepth, Theme};
    use ratatui::text::Span;

    const ICONS: [Icon; 18] = [
        Icon::Waiting,
        Icon::Busy,
        Icon::Configure,
        Icon::Ready,
        Icon::Encoding,
        Icon::Searching,
        Icon::Ripping,
        Icon::Verifying,
        Icon::Success,
        Icon::Warning,
        Icon::Skipped,
        Icon::Error,
        Icon::Connection,
        Icon::ParentFolder,
        Icon::Folder,
        Icon::Video,
        Icon::Disc,
        Icon::EmptyDrive,
    ];

    #[test]
    fn every_icon_and_animation_frame_takes_one_cell_in_every_set() {
        let mut p = Theme::default().palette(ColorDepth::TrueColor);
        for icons in Icons::ALL {
            p.icons = icons;
            for icon in ICONS {
                for frame in [None, Some(0), Some(1), Some(2), Some(3), Some(7)] {
                    p.frame = frame;
                    for glyph in [p.icon(icon), p.busy(icon)] {
                        assert_eq!(Span::raw(glyph).width(), 1, "{icons:?} {icon:?}");
                        assert!(icons != Icons::Ascii || glyph.is_ascii());
                    }
                }
            }
        }
        // The first twelve icons in this order are the job stages and outcomes.
        for set in 0..3 {
            for (i, icon) in ICONS[..12].iter().enumerate() {
                for other in &ICONS[..i] {
                    assert_ne!(
                        icon.glyphs()[set],
                        other.glyphs()[set],
                        "{icon:?} {other:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn cycling_visits_every_choice_and_returns() {
        let mut icons = Icons::default();
        for expected in Icons::ALL {
            assert_eq!(icons, expected);
            assert_eq!(icons.cycle(true).cycle(false), icons);
            icons = icons.cycle(true);
        }
        assert_eq!(icons, Icons::Unicode);
        assert_eq!(Borders::Rounded.toggle(), Borders::Plain);
        assert_eq!(Borders::Plain.toggle(), Borders::Rounded);
    }

    #[test]
    fn a_still_or_static_icon_never_animates() {
        let mut p = Theme::default().palette(ColorDepth::TrueColor);
        assert_eq!(p.busy(Icon::Verifying), "◈");
        p.frame = Some(1);
        assert_eq!(p.busy(Icon::Verifying), "◓");
        assert_eq!(p.icon(Icon::Encoding), "▶");
    }
}
