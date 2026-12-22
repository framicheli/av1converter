//! Terminal-independent theme choices and their resolved drawing colors.

use super::icons::{Borders, Icons};
use ratatui::style::Color;
use serde::{Deserialize, Serialize};

/// The serialized spelling is independent of the name shown in Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    TokyoNight,
    CatppuccinMocha,
    CatppuccinLatte,
    Dracula,
    Nord,
    Gruvbox,
    Monochrome,
    TerminalDefault,
}

/// Color support of the display, not a preference to persist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    Basic,
    Indexed,
    TrueColor,
}

impl ColorDepth {
    pub fn detect() -> Self {
        Self::from_hints(
            &std::env::var("TERM").unwrap_or_default(),
            &std::env::var("COLORTERM").unwrap_or_default(),
        )
    }

    /// Resolve TERM and COLORTERM once at startup, independent of transport.
    pub fn from_hints(term: &str, colorterm: &str) -> Self {
        if term == "dumb" {
            Self::Basic
        } else if colorterm.eq_ignore_ascii_case("truecolor")
            || colorterm.eq_ignore_ascii_case("24bit")
            || term.ends_with("-direct")
        {
            Self::TrueColor
        } else if term.contains("256color") {
            Self::Indexed
        } else {
            Self::Basic
        }
    }
}

/// Resolved drawing style: surface and semantic colors, icons and borders.
/// A `Reset` color inherits the terminal's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub canvas: Color,
    pub panel: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub info: Color,
    pub success: Color,
    pub warning: Color,
    pub caution: Color,
    pub danger: Color,
    pub icons: Icons,
    pub borders: Borders,
    /// Animation step for work without a percentage, or `None` to stay still.
    pub frame: Option<usize>,
}

impl Theme {
    pub const ALL: [Self; 8] = [
        Self::TokyoNight,
        Self::CatppuccinMocha,
        Self::CatppuccinLatte,
        Self::Dracula,
        Self::Nord,
        Self::Gruvbox,
        Self::Monochrome,
        Self::TerminalDefault,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::CatppuccinLatte => "Catppuccin Latte",
            Self::TokyoNight => "Tokyo Night",
            Self::Dracula => "Dracula",
            Self::Nord => "Nord",
            Self::Gruvbox => "Gruvbox",
            Self::Monochrome => "Monochrome",
            Self::TerminalDefault => "Terminal Default",
        }
    }

    pub fn cycle(self, forward: bool) -> Self {
        let index = Self::ALL
            .iter()
            .position(|&id| id == self)
            .expect("theme in cycle");
        let len = Self::ALL.len();
        Self::ALL[(index + if forward { 1 } else { len - 1 }) % len]
    }

    /// Each swatch pairs an RGB value with a hand-picked xterm-256 equivalent.
    /// Basic terminals keep their own surface colors rather than approximating
    /// light and dark backgrounds with the user's configurable ANSI colors.
    pub fn palette(self, depth: ColorDepth) -> Palette {
        let c = |rgb, index| {
            if depth == ColorDepth::TrueColor {
                Color::from_u32(rgb)
            } else {
                Color::Indexed(index)
            }
        };
        match self {
            Self::Monochrome => Palette::MONO,
            Self::TerminalDefault => Palette::ANSI,
            _ if depth == ColorDepth::Basic => Palette::ANSI,
            Self::CatppuccinMocha => Palette {
                canvas: c(0x1e_1e_2e, 234),
                panel: c(0x18_18_25, 233),
                border: c(0x6c_70_86, 243),
                text: c(0xcd_d6_f4, 189),
                muted: c(0xa6_ad_c8, 146),
                accent: c(0xcb_a6_f7, 183),
                info: c(0x89_dc_eb, 117),
                success: c(0xa6_e3_a1, 150),
                warning: c(0xf9_e2_af, 223),
                caution: c(0xfa_b3_87, 216),
                danger: c(0xf3_8b_a8, 211),
                ..Palette::MONO
            },
            // Darker accents on Latte retain contrast on both light surfaces.
            Self::CatppuccinLatte => Palette {
                canvas: c(0xef_f1_f5, 255),
                panel: c(0xe6_e9_ef, 254),
                border: c(0x7c_7f_93, 244),
                text: c(0x4c_4f_69, 60),
                muted: c(0x5c_5f_77, 59),
                accent: c(0x72_20_cf, 55),
                info: c(0x15_55_b5, 25),
                success: c(0x26_65_1c, 22),
                warning: c(0x82_52_02, 94),
                caution: c(0xa0_40_0a, 88),
                danger: c(0xb0_13_3f, 125),
                ..Palette::MONO
            },
            Self::TokyoNight => Palette {
                canvas: c(0x1a_1b_26, 234),
                panel: c(0x24_28_3b, 235),
                border: c(0x56_5f_89, 60),
                text: c(0xc0_ca_f5, 189),
                muted: c(0x9a_a5_ce, 146),
                accent: c(0x7a_a2_f7, 111),
                info: c(0x7d_cf_ff, 117),
                success: c(0x9e_ce_6a, 149),
                warning: c(0xe0_af_68, 179),
                caution: c(0x00ff_9e64, 215),
                danger: c(0xf7_76_8e, 210),
                ..Palette::MONO
            },
            Self::Dracula => Palette {
                canvas: c(0x28_2a_36, 235),
                panel: c(0x21_22_2c, 234),
                border: c(0x62_72_a4, 61),
                text: c(0xf8_f8_f2, 255),
                muted: c(0xb0_b8_d4, 146),
                accent: c(0xbd_93_f9, 141),
                info: c(0x8b_e9_fd, 123),
                success: c(0x50_fa_7b, 84),
                warning: c(0xf1_fa_8c, 228),
                caution: c(0xff_b8_6c, 215),
                danger: c(0xff_6e_6e, 210),
                ..Palette::MONO
            },
            Self::Nord => Palette {
                canvas: c(0x2e_34_40, 236),
                panel: c(0x3b_42_52, 237),
                border: c(0x81_a1_c1, 110),
                text: c(0xec_ef_f4, 255),
                muted: c(0xd8_de_e9, 253),
                accent: c(0x88_c0_d0, 110),
                info: c(0x8f_bc_bb, 115),
                success: c(0xa3_be_8c, 150),
                warning: c(0xeb_cb_8b, 222),
                caution: c(0xf0_ac_8e, 216),
                danger: c(0xfa_9b_a4, 217),
                ..Palette::MONO
            },
            Self::Gruvbox => Palette {
                canvas: c(0x28_28_28, 235),
                panel: c(0x32_30_2f, 236),
                border: c(0x92_83_74, 101),
                text: c(0xeb_db_b2, 223),
                muted: c(0xbd_ae_93, 144),
                accent: c(0xfe_80_19, 208),
                info: c(0x83_a5_98, 109),
                success: c(0xb8_bb_26, 142),
                warning: c(0xfa_bd_2f, 214),
                caution: c(0xff_99_55, 215),
                danger: c(0xff_78_68, 210),
                ..Palette::MONO
            },
        }
    }
}

impl Palette {
    const MONO: Self = Self {
        canvas: Color::Reset,
        panel: Color::Reset,
        border: Color::Reset,
        text: Color::Reset,
        muted: Color::Reset,
        accent: Color::Reset,
        info: Color::Reset,
        success: Color::Reset,
        warning: Color::Reset,
        caution: Color::Reset,
        danger: Color::Reset,
        icons: Icons::Unicode,
        borders: Borders::Rounded,
        frame: None,
    };

    const ANSI: Self = Self {
        accent: Color::Cyan,
        info: Color::Cyan,
        success: Color::Green,
        warning: Color::Yellow,
        caution: Color::Magenta,
        danger: Color::Red,
        ..Self::MONO
    };
}

#[cfg(test)]
mod tests {
    use super::{ColorDepth, Palette, Theme};
    use crate::app::MessageKind;
    use ratatui::{
        Terminal,
        backend::TestBackend,
        layout::Rect,
        style::{Color, Modifier},
        text::Span,
        widgets::{Clear, Paragraph},
    };

    #[test]
    fn settings_cycle_in_stable_order_and_round_trip_their_ids() {
        let ids = [
            "tokyo-night",
            "catppuccin-mocha",
            "catppuccin-latte",
            "dracula",
            "nord",
            "gruvbox",
            "monochrome",
            "terminal-default",
        ];
        let mut current = Theme::default();
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(current, Theme::ALL[i]);
            assert_eq!(serde_json::to_value(current).unwrap(), *id);
            assert_eq!(
                serde_json::from_value::<Theme>((*id).into()).unwrap(),
                current
            );
            assert!(
                !Theme::ALL[..i]
                    .iter()
                    .any(|other| other.name() == current.name())
            );
            let next = current.cycle(true);
            assert_eq!(next.cycle(false), current);
            current = next;
        }
        assert_eq!(current, Theme::default());
        assert!(serde_json::from_str::<Theme>(r#""unknown""#).is_err());
    }

    #[test]
    fn color_hints_select_only_supported_swatch_types() {
        use ColorDepth::{Basic, Indexed, TrueColor};
        for (term, hint, expected) in [
            ("", "", Basic),
            ("dumb", "truecolor", Basic),
            ("screen-256color", "", Indexed),
            ("xterm-direct", "", TrueColor),
            ("tmux-256color", "TrueColor", TrueColor),
            ("xterm", "24bit", TrueColor),
        ] {
            assert_eq!(ColorDepth::from_hints(term, hint), expected);
        }
        for depth in [Basic, Indexed, TrueColor] {
            assert_eq!(Theme::TerminalDefault.palette(depth), Palette::ANSI);
            assert_eq!(Theme::Monochrome.palette(depth), Palette::MONO);
        }
        for theme in Theme::ALL {
            if theme != Theme::Monochrome {
                assert_eq!(theme.palette(Basic), Palette::ANSI);
            }
        }
        assert_eq!(
            Theme::default().palette(TrueColor).canvas,
            Color::Rgb(26, 27, 38)
        );
        assert_eq!(
            Theme::default().palette(Indexed).canvas,
            Color::Indexed(234)
        );
    }

    /// Relative luminance of an sRGB or fixed xterm-256 swatch.
    fn luminance(color: Color) -> f64 {
        let [r, g, b] = match color {
            Color::Rgb(r, g, b) => [r, g, b],
            Color::Indexed(i @ 232..=255) => [8 + (i - 232) * 10; 3],
            Color::Indexed(i @ 16..=231) => {
                let n = i - 16;
                [n / 36, n / 6 % 6, n % 6].map(|v| if v == 0 { 0 } else { 55 + 40 * v })
            }
            _ => panic!("not an explicit color: {color:?}"),
        }
        .map(|v| {
            let s = f64::from(v) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn explicit_text_colors_contrast_with_both_surfaces_and_selection() {
        for theme in Theme::ALL {
            if matches!(theme, Theme::Monochrome | Theme::TerminalDefault) {
                continue;
            }
            for depth in [ColorDepth::TrueColor, ColorDepth::Indexed] {
                let p = theme.palette(depth);
                let check = |fg, bg| {
                    let (a, b) = (luminance(fg), luminance(bg));
                    let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                    assert!(ratio >= 4.5, "{theme:?} {fg:?} on {bg:?}: {ratio:.2}");
                };
                for fg in [
                    p.text, p.muted, p.accent, p.info, p.success, p.warning, p.caution, p.danger,
                ] {
                    check(fg, p.canvas);
                    check(fg, p.panel);
                }
                check(p.selected().fg.unwrap(), p.selected().bg.unwrap());
            }
        }
    }

    #[test]
    fn scores_and_messages_keep_their_semantic_roles() {
        let p = Theme::Dracula.palette(ColorDepth::TrueColor);
        for (score, color) in [
            (95.0, p.info),
            (94.99, p.success),
            (90.0, p.success),
            (89.99, p.warning),
            (85.0, p.warning),
            (84.99, p.caution),
            (80.0, p.caution),
            (79.99, p.danger),
        ] {
            assert_eq!(p.vmaf(score), color);
        }
        for (kind, color) in [
            (MessageKind::Info, p.info),
            (MessageKind::Success, p.success),
            (MessageKind::Warning, p.warning),
            (MessageKind::Error, p.danger),
        ] {
            assert_eq!(p.message(kind), color);
        }
    }

    #[test]
    fn a_preview_repaints_surfaces_and_preserves_selection_without_color() {
        let mut terminal = Terminal::new(TestBackend::new(24, 7)).unwrap();
        for theme in Theme::ALL {
            let p = theme.palette(ColorDepth::TrueColor);
            terminal
                .draw(|frame| {
                    p.paint_canvas(frame);
                    let panel = Rect::new(1, 1, 22, 5);
                    frame.render_widget(Clear, panel);
                    frame.render_widget(p.block(true), panel);
                    frame.render_widget(
                        Paragraph::new(vec![
                            Span::styled("> Error", p.selected()).into(),
                            Span::styled("Disabled", p.disabled()).into(),
                            Span::styled("Enter", p.key_hint()).into(),
                        ]),
                        Rect::new(2, 2, 20, 3),
                    );
                })
                .unwrap();
            let buf = terminal.backend().buffer();
            assert_eq!(buf[(0, 0)].bg, p.canvas);
            assert_eq!(buf[(1, 1)].fg, p.accent);
            assert_eq!(buf[(20, 2)].bg, p.panel);
            let row: String = (2..9).map(|x| buf[(x, 2)].symbol()).collect();
            assert_eq!(row, "> Error");
            assert!(buf[(2, 2)].modifier.contains(Modifier::BOLD));
            if p.canvas == Color::Reset {
                assert!(buf[(2, 2)].modifier.contains(Modifier::REVERSED));
            } else {
                assert_eq!(buf[(2, 2)].fg, p.canvas);
                assert_eq!(buf[(2, 2)].bg, p.accent);
            }
            assert!(buf[(2, 3)].modifier.contains(Modifier::DIM));
            assert_eq!(buf[(2, 4)].fg, p.warning);
            assert_eq!(p.progress().fg, Some(p.success));
            assert_eq!(p.progress().bg, Some(p.panel));
        }
    }
}
