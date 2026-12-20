//! Design tokens and WCAG contrast helpers ported from RC8 (`src/lib/visual/policy.ts`,
//! `src/react/deck.css`, `launcher.css`, `pixel-reference.css`, `library-reference.css`,
//! `reference-detail.css`).
use crate::model::{Preferences, Theme};
use crate::visual::Frame;

/// Exact port of `accentText` from `src/lib/visual/policy.ts`.
pub fn accent_text(hex: u32) -> u32 {
    let channel = |shift: u32| {
        let v = ((hex >> shift) & 0xff) as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0);
    if (luminance + 0.05) / 0.05 >= 1.05 / (luminance + 0.05) {
        0x000000
    } else {
        0xffffff
    }
}

/// Linear mix between two RGB colors (`t` in 0.0..=1.0).
pub fn mix_rgb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let x = ((a >> shift) & 0xff) as f32;
        let y = ((b >> shift) & 0xff) as f32;
        (x + (y - x) * t).round().clamp(0.0, 255.0) as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: u32,
    pub side: u32,
    pub workspace: u32,
    pub panel: u32,
    pub elevated: u32,
    pub input: u32,
    pub border: u32,
    pub border_subtle: u32,
    pub text: u32,
    pub secondary: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_fg: u32,
    pub accent_hover: u32,
    pub pixel: bool,
    pub light: bool,
    pub frame: Frame,
    pub panel_frame: Frame,
    pub library: u32,
    pub library_card: u32,
    pub nav_active_bg: u32,
    pub nav_active_border: u32,
    pub nav_hover_bg: u32,
    pub nav_idle_text: u32,
    pub settings_active_bg: u32,
    pub preview_canvas: u32,
    pub preview_block: u32,
    pub quick_bg: u32,
    pub quick_border: u32,
    pub quick_pill_bg: u32,
    pub quick_pill_border: u32,
    pub heat_empty: u32,
    pub error: u32,
}

impl Palette {
    pub fn new(pref: &Preferences) -> Self {
        let accent = pref.accent & 0xffffff;
        let accent_fg = accent_text(accent);
        let pixel = pref.pixel;
        match pref.theme {
            Theme::Dark => Self {
                bg: 0x10131b,
                side: 0x0e111c,
                workspace: 0x171c28,
                panel: 0x202634,
                elevated: if pixel { 0x292d3c } else { 0x292f3d },
                input: 0x0a0d15,
                border: 0x32394a,
                border_subtle: 0x252b38,
                text: 0xf1f4fa,
                secondary: 0xb6bfce,
                muted: 0x98a4b8,
                accent,
                accent_fg,
                accent_hover: mix_rgb(accent, 0xffffff, 0.16),
                pixel,
                light: false,
                frame: Frame {
                    edge: 0x050810,
                    high: 0x555b62,
                    low: 0x1a1e2a,
                },
                panel_frame: Frame {
                    edge: 0x050810,
                    high: 0x3d4454,
                    low: 0x131722,
                },
                library: 0x171b24,
                library_card: 0x202530,
                nav_active_bg: 0x20252e,
                nav_active_border: if pixel { 0x050810 } else { 0x32394a },
                nav_hover_bg: 0x191e29,
                nav_idle_text: 0x969aa5,
                settings_active_bg: 0x202530,
                preview_canvas: 0x10131b,
                preview_block: 0x252c38,
                quick_bg: if pixel { 0x080c15 } else { 0x0a1428 },
                quick_border: if pixel { 0x050810 } else { 0x526484 },
                quick_pill_bg: 0x1b2537,
                quick_pill_border: 0x33415a,
                heat_empty: 0x363c48,
                error: 0xff8b92,
            },
            Theme::Light => Self {
                bg: 0xe9eef6,
                side: 0xedf2f9,
                workspace: 0xedf2f9,
                panel: 0xfcfdff,
                elevated: if pixel { 0xe4e8ef } else { 0xfcfdff },
                input: 0xf8faff,
                border: 0xc5d2e4,
                border_subtle: 0xd8e1ee,
                text: 0x18253b,
                secondary: 0x3b4d66,
                muted: 0x536985,
                accent,
                accent_fg,
                accent_hover: mix_rgb(accent, 0x000000, 0.1),
                pixel,
                light: true,
                frame: Frame {
                    edge: 0x818a99,
                    high: 0xffffff,
                    low: 0xb3bdcb,
                },
                panel_frame: Frame {
                    edge: 0x9aa5b6,
                    high: 0xffffff,
                    low: 0xc8d1de,
                },
                library: 0xedf2f9,
                library_card: 0xfcfdff,
                nav_active_bg: 0xfcfdff,
                nav_active_border: 0xb7c5d9,
                nav_hover_bg: 0xe2eaf7,
                nav_idle_text: 0x536985,
                settings_active_bg: 0xe2eaf7,
                preview_canvas: 0xe4e9f2,
                preview_block: 0xcbd5e4,
                quick_bg: if pixel { 0x080c15 } else { 0x0e182b },
                quick_border: if pixel { 0x050810 } else { 0x2c3c58 },
                quick_pill_bg: 0x1a263b,
                quick_pill_border: 0x354764,
                heat_empty: 0xdce2ec,
                error: 0xb42331,
            },
            Theme::Oled => Self {
                bg: 0x000000,
                side: 0x000000,
                workspace: 0x08090d,
                panel: 0x0e1015,
                elevated: if pixel { 0x181b23 } else { 0x151922 },
                input: 0x07080b,
                border: 0x282d38,
                border_subtle: 0x1d212b,
                text: 0xf1f4fa,
                secondary: 0xb6bfce,
                muted: 0x98a4b8,
                accent,
                accent_fg,
                accent_hover: mix_rgb(accent, 0xffffff, 0.16),
                pixel,
                light: false,
                frame: Frame {
                    edge: 0x282c35,
                    high: 0x424750,
                    low: 0x090b10,
                },
                panel_frame: Frame {
                    edge: 0x282c35,
                    high: 0x353942,
                    low: 0x090b10,
                },
                library: 0x08090d,
                library_card: 0x0e1015,
                nav_active_bg: 0x171b24,
                nav_active_border: 0x282c35,
                nav_hover_bg: 0x12151d,
                nav_idle_text: 0x8f96a4,
                settings_active_bg: 0x141821,
                preview_canvas: 0x000000,
                preview_block: 0x181b23,
                quick_bg: if pixel { 0x080c15 } else { 0x0a101d },
                quick_border: if pixel { 0x282c35 } else { 0x323f56 },
                quick_pill_bg: 0x141c2c,
                quick_pill_border: 0x2a374e,
                heat_empty: 0x242832,
                error: 0xff8b92,
            },
        }
    }

    /// Surface using active style (Pixel stepped frame vs Modern rounded border).
    pub fn surface(self, bg: u32, bevel: bool) -> gpui::Div {
        let frame = if self.pixel {
            if bevel {
                self.frame
            } else {
                self.panel_frame
            }
        } else {
            Frame {
                edge: self.border,
                ..self.frame
            }
        };
        crate::visual::surface(self.pixel, bg, frame, bevel, if bevel { 4. } else { 6. })
    }

    pub fn surface_accent(self, bg: u32, bevel: bool) -> gpui::Div {
        crate::visual::surface(
            self.pixel,
            bg,
            Frame {
                edge: self.accent,
                high: mix_rgb(self.accent, 0xffffff, 0.25),
                low: mix_rgb(self.accent, 0x000000, 0.35),
            },
            bevel,
            if bevel { 4. } else { 6. },
        )
    }

    pub fn surface_outlined(self, bg: u32, edge: u32, bevel: bool, radius: f32) -> gpui::Div {
        crate::visual::surface(
            self.pixel,
            bg,
            Frame {
                edge,
                high: self.frame.high,
                low: self.frame.low,
            },
            bevel,
            radius,
        )
    }

    pub fn panel(self) -> gpui::Div {
        use gpui::prelude::*;
        self.surface(self.panel, false).flex().flex_col().gap_3().p_4()
    }

    pub fn muted(self, value: impl Into<gpui::SharedString>) -> gpui::Div {
        use gpui::{div, px, rgb, ParentElement, Styled};
        let value: gpui::SharedString = value.into();
        div().text_size(px(12.)).text_color(rgb(self.muted)).child(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accent_text_matches_rc8_wcag() {
        assert_eq!(accent_text(0x3b82f6), 0x000000);
        assert_eq!(accent_text(0x293f91), 0xffffff);
        assert_eq!(accent_text(0xffffff), 0x000000);
        assert_eq!(accent_text(0x000000), 0xffffff);
        assert_eq!(accent_text(0xeab308), 0x000000);
    }
}
