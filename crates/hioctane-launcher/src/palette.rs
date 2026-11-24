//! The settings window's colours and sizes, in the SDK's roles
//! (`rea_launcher_ui::theme`).
//!
//! Deep slate-navy base with electric amber-orange accent inspired by
//! Hi-Octane's futuristic hover-racer HUD, verified against WCAG AA.

use rea_launcher_ui::egui::Color32;
use rea_launcher_ui::theme::{Metrics, Palette, tint};

pub const BASE: Color32 = Color32::from_rgb(0x11, 0x15, 0x1d);
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x22, 0x2e);
pub const LINE: Color32 = Color32::from_rgb(0x70, 0x7b, 0x8e);
pub const INK: Color32 = Color32::from_rgb(0xf2, 0xf5, 0xfa);
pub const MUTED: Color32 = Color32::from_rgb(0xa8, 0xb4, 0xc6);
pub const ACCENT: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x2d);
pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x8a, 0x7a);

pub const PALETTE: Palette = Palette {
    base: BASE,
    panel: PANEL,
    line: LINE,
    ink: INK,
    muted: MUTED,
    action: ACCENT,
    action_hover: Color32::from_rgb(0xff, 0xb8, 0x4d),
    on_action: BASE,
    select: ACCENT,
    on_select: BASE,
    error: ERROR,
    disabled_ink: Color32::from_rgb(0x6b, 0x76, 0x88),
    disabled_line: Color32::from_rgb(0x2a, 0x33, 0x42),
    focus: INK,
    selection: tint(ACCENT, 128),
};

pub const METRICS: Metrics = Metrics::DEFAULT;

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher_ui::theme;

    #[test]
    fn the_palette_meets_wcag_aa() {
        assert_eq!(
            theme::contrast_problems(&PALETTE, &METRICS),
            Vec::<String>::new()
        );
    }

    #[test]
    fn no_text_is_too_small() {
        assert_eq!(theme::text_size_problems(&METRICS), Vec::<String>::new());
    }
}
