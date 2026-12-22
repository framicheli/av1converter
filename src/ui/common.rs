use super::theme::Palette;
use crate::app::MessageKind;
use crate::i18n::{Language, Msg, t};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, ListItem},
};

/// Rows `text` fills when word-wrapped to `width` cells. Words break at
/// spaces; a word wider than the row breaks between characters, as ratatui
/// wraps it.
pub fn wrapped_rows(text: &str, width: u16) -> u16 {
    let width = usize::from(width.max(1));
    let rows: usize = text
        .lines()
        .map(|line| {
            let mut rows = 1;
            let mut used = 0;
            for word in line.split(' ').filter(|word| !word.is_empty()) {
                let word_width = Line::raw(word).width();
                if used > 0 && used + 1 + word_width <= width {
                    used += 1 + word_width;
                    continue;
                }
                if used > 0 {
                    rows += 1;
                    used = 0;
                }
                if word_width <= width {
                    used = word_width;
                    continue;
                }
                let mut buf = [0u8; 4];
                for ch in word.chars() {
                    let ch_width = Line::raw(&*ch.encode_utf8(&mut buf)).width();
                    if used + ch_width > width {
                        rows += 1;
                        used = 0;
                    }
                    used += ch_width;
                }
            }
            rows
        })
        .sum();
    u16::try_from(rows).unwrap_or(u16::MAX)
}

/// Translate a job status `reason` string for display.
///
/// Reasons are stored in English internally (some are compared as sentinels,
/// e.g. `"Cancelled"`). Known reasons are localized here; anything else (such as
/// a raw error from an external tool) is passed through unchanged.
pub fn translate_reason(lang: Language, reason: &str) -> String {
    match reason {
        "Cancelled" => t(lang, Msg::Cancelled).to_string(),
        other => other.to_string(),
    }
}

/// Create a centered rectangle within a given area
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let percent_x = percent_x.min(100);
    let percent_y = percent_y.min(100);
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// The existing screens retain their original score colors until migrated.
pub fn get_vmaf_color(score: f64) -> Color {
    Palette {
        caution: Color::Rgb(255, 165, 0),
        ..Palette::ANSI
    }
    .vmaf(score)
}

impl Palette {
    pub fn vmaf(self, score: f64) -> Color {
        if score >= 95.0 {
            self.info
        } else if score >= 90.0 {
            self.success
        } else if score >= 85.0 {
            self.warning
        } else if score >= 80.0 {
            self.caution
        } else {
            self.danger
        }
    }

    pub fn message(self, kind: MessageKind) -> Color {
        match kind {
            MessageKind::Info => self.info,
            MessageKind::Success => self.success,
            MessageKind::Warning => self.warning,
            MessageKind::Error => self.danger,
        }
    }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Screen migration follows palette tests")
)]
impl Palette {
    pub fn paint_canvas(self, frame: &mut ratatui::Frame) {
        frame.render_widget(
            Block::default().style(Style::new().fg(self.text).bg(self.canvas)),
            frame.area(),
        );
    }

    /// Apply after clearing a popup so its empty cells also use the panel surface.
    pub fn block(self, focused: bool) -> Block<'static> {
        Block::bordered()
            .style(Style::new().fg(self.text).bg(self.panel))
            .border_style(if focused {
                self.heading()
            } else {
                Style::new().fg(self.border)
            })
    }

    pub fn heading(self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn key_hint(self) -> Style {
        Style::new().fg(self.warning).add_modifier(Modifier::BOLD)
    }

    pub fn disabled(self) -> Style {
        Style::new().fg(self.muted).add_modifier(Modifier::DIM)
    }

    pub fn selected(self) -> Style {
        let style = Style::new().add_modifier(Modifier::BOLD);
        if self.canvas == Color::Reset {
            style.add_modifier(Modifier::REVERSED)
        } else {
            style.fg(self.canvas).bg(self.accent)
        }
    }

    pub fn progress(self) -> Style {
        Style::new().fg(self.success).bg(self.panel)
    }
}

/// Draws `app.message` on one line across the frame's top margin row.
pub fn render_margin_message(f: &mut ratatui::Frame, app: &crate::app::App) {
    if let Some(msg) = app.message.as_deref() {
        let area = f.area();
        let row = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 1);
        let line = ratatui::widgets::Paragraph::new(truncate_end(msg, usize::from(row.width)))
            .style(Style::default().fg(message_color(app.message_kind)));
        f.render_widget(line, row);
    }
}

pub fn message_color(kind: MessageKind) -> Color {
    Palette::ANSI.message(kind)
}

/// Fit `text` to terminal-cell width, replacing the dropped tail with "…".
pub fn truncate_end(text: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if Line::raw(text).width() <= max_width {
        return text.to_string();
    }
    let mut kept = String::new();
    for character in text.chars() {
        let candidate = format!("{kept}{character}…");
        if Line::raw(&candidate).width() > max_width {
            break;
        }
        kept.push(character);
    }
    kept.push('…');
    kept
}

/// Create a menu item with selection styling
pub fn create_menu_item(text: &str, index: usize, selected: usize) -> ListItem<'static> {
    let style = if index == selected {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let prefix = if index == selected { "> " } else { "  " };
    ListItem::new(format!("{prefix}{text}")).style(style)
}

pub use crate::i18n::quality_description as get_quality_description;

#[cfg(test)]
mod tests {
    use super::{truncate_end, wrapped_rows};

    #[test]
    fn a_text_wider_than_the_room_keeps_its_start() {
        assert_eq!(truncate_end("[1/3] Encoding: movie.mkv", 10), "[1/3] Enc…");
        assert_eq!(truncate_end("short", 10), "short");
        assert_eq!(truncate_end("abc", 0), "");
        assert_eq!(truncate_end("字字字", 4), "字…");
    }

    #[test]
    fn a_long_cjk_word_fills_rows_by_whole_characters() {
        assert_eq!(wrapped_rows(&"字".repeat(41), 41), 3);
        assert_eq!(wrapped_rows(&"字".repeat(20), 41), 1);
        assert_eq!(wrapped_rows(&"a".repeat(82), 41), 2);
        assert_eq!(wrapped_rows("word word", 4), 2);
    }
}
