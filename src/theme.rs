//! The look of the tool itself, taken from engineering-notes.gngtgg.space
//! (its Tailwind tokens: slate greys, the "iris" accent, JetBrains Mono for code).

use gpui::{BoxShadow, Hsla, point, px, rgba};

/// Inter everywhere, so desktop and browser look the same (GPUI's web build can't use system fonts).
pub const UI_FONT: &str = "Inter";
/// Inter's large-size cut; browsers switch Inter to this design at display sizes.
pub const TITLE_FONT: &str = "Inter Display";
/// macOS thickens text strokes when drawing (GPUI copies CoreGraphics font smoothing),
/// so the same weight looks bolder there than in the browser.
#[cfg(target_os = "macos")]
pub const BUTTON_WEIGHT: gpui::FontWeight = gpui::FontWeight::NORMAL;
#[cfg(not(target_os = "macos"))]
pub const BUTTON_WEIGHT: gpui::FontWeight = gpui::FontWeight::MEDIUM;
pub const MONO_FONT: &str = "JetBrains Mono";

pub const SLATE_100: u32 = 0xf1f5f9;
pub const SLATE_200: u32 = 0xe2e8f0;
pub const SLATE_300: u32 = 0xcad5e2;
pub const SLATE_400: u32 = 0x90a1b9;
pub const SLATE_500: u32 = 0x62748e;
pub const SLATE_600: u32 = 0x45556c;
pub const SLATE_800: u32 = 0x1d293d;
pub const SLATE_900: u32 = 0x0f172b;

pub const IRIS_200: u32 = 0xdde3ff;
pub const IRIS_600: u32 = 0x6b72ff;
pub const IRIS_1000: u32 = 0x020210;

pub const CORAL_500: u32 = 0xf97774;

/// The page background: iris-100 at 26% over white.
pub const PAGE_BG: u32 = 0xfbfbff;

fn shadow(x: f32, y: f32, blur: f32, spread: f32, color: u32, inset: bool) -> BoxShadow {
    let color: Hsla = rgba(color).into();
    BoxShadow {
        color,
        offset: point(px(x), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset,
    }
}

/// The site's `--shadow-card`: a soft inner highlight plus a hairline outline.
pub fn card_shadow() -> Vec<BoxShadow> {
    vec![
        shadow(0.0, 12.5, 17.5, 0.0, 0xffffff80, true),
        shadow(0.0, -1.875, 1.875, 0.0, 0x13136c0a, true),
        shadow(0.0, -3.75, 0.312, 0.0, 0x13136d0a, true),
        shadow(0.0, 12.0, 16.0, 0.0, 0x12078f0a, false),
        shadow(0.0, 1.25, 2.5, 0.0, 0x0e094814, false),
        shadow(0.0, 0.0, 0.0, 1.0, 0x0e09480a, false),
    ]
}

/// The last layer of `--shadow-card`: a 1px hairline, used instead of borders.
pub fn hairline() -> Vec<BoxShadow> {
    vec![shadow(0.0, 0.0, 0.0, 1.0, 0x0e09480a, false)]
}

/// Tailwind's `shadow-md shadow-slate-300`, on the site's active top-navigation link.
pub fn nav_active_shadow() -> Vec<BoxShadow> {
    vec![
        shadow(0.0, 4.0, 6.0, -1.0, (SLATE_300 << 8) | 0xff, false),
        shadow(0.0, 2.0, 4.0, -2.0, (SLATE_300 << 8) | 0xff, false),
    ]
}

/// The shadow under an iOS slider knob.
pub fn ios_thumb_shadow() -> Vec<BoxShadow> {
    vec![
        shadow(0.0, 0.5, 4.0, 0.0, 0x0000001f, false),
        shadow(0.0, 6.0, 13.0, 0.0, 0x0000001f, false),
        shadow(0.0, 0.0, 0.0, 0.5, 0x0000000a, false),
    ]
}
