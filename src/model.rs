//! The values the editors change. The preview and the generated code both read
//! from these structs, so they always show the same thing.

use gpui::{
    Background, BoxShadow, ColorSpace, Hsla, hsla, linear_color_stop, linear_gradient, point, px,
};

/// A color as people usually think of it: hue in degrees, the rest in percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub hue: f32,        // 0–360
    pub saturation: f32, // 0–100
    pub lightness: f32,  // 0–100
    pub alpha: f32,      // 0–100
}

impl Color {
    pub const fn new(hue: f32, saturation: f32, lightness: f32, alpha: f32) -> Self {
        Self {
            hue,
            saturation,
            lightness,
            alpha,
        }
    }

    /// GPUI's `hsla()` wants every channel in 0.0–1.0, including hue.
    pub fn gpui_channels(&self) -> [f32; 4] {
        [
            round(self.hue / 360.0, 4),
            round(self.saturation / 100.0, 3),
            round(self.lightness / 100.0, 3),
            round(self.alpha / 100.0, 3),
        ]
    }

    pub fn to_hsla(self) -> Hsla {
        let [h, s, l, a] = self.gpui_channels();
        hsla(h, s, l, a)
    }

    /// Hex text like `#3b82f6` (or `#3b82f6cc` when not fully opaque).
    pub fn to_hex(self) -> String {
        let rgba = self.to_hsla().to_rgb();
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let (r, g, b, a) = (byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a));
        if a == 255 {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }

    /// Saturation and value (brightness) in the HSV model, 0–100, used by the picker square.
    pub fn hsv(&self) -> (f32, f32) {
        let (s, l) = (self.saturation / 100.0, self.lightness / 100.0);
        let v = l + s * l.min(1.0 - l);
        let s_v = match v {
            0.0 => 0.0,
            _ => 2.0 * (1.0 - l / v),
        };
        (s_v * 100.0, v * 100.0)
    }

    /// Sets saturation and lightness from HSV values (0–100). Hue and alpha stay the same.
    pub fn set_hsv(&mut self, saturation: f32, value: f32) {
        let (s_v, v) = (saturation / 100.0, value / 100.0);
        let l = v * (1.0 - s_v / 2.0);
        let s = match l {
            // Black and white have no saturation, and the division below would be 0 / 0.
            0.0 | 1.0 => 0.0,
            _ => (v - l) / l.min(1.0 - l),
        };
        self.saturation = s * 100.0;
        self.lightness = l * 100.0;
    }

    /// Reads `#rgb`, `#rrggbb` or `#rrggbbaa` (the `#` is optional).
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.trim().trim_start_matches('#');
        let expanded: String = match hex.len() {
            3 => hex.chars().flat_map(|c| [c, c]).collect::<String>() + "ff",
            6 => format!("{hex}ff"),
            8 => hex.to_string(),
            _ => return None,
        };
        let value = u32::from_str_radix(&expanded, 16).ok()?;
        let color: Hsla = gpui::rgba(value).into();
        Some(Self::new(
            color.h * 360.0,
            color.s * 100.0,
            color.l * 100.0,
            color.a * 100.0,
        ))
    }
}

/// One layer of a box shadow. Mirrors every field of `gpui::BoxShadow`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub color: Color,
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub inset: bool,
}

impl ShadowLayer {
    pub fn to_box_shadow(self) -> BoxShadow {
        BoxShadow {
            color: self.color.to_hsla(),
            offset: point(px(self.offset_x), px(self.offset_y)),
            blur_radius: px(self.blur),
            spread_radius: px(self.spread),
            inset: self.inset,
        }
    }
}

impl Default for ShadowLayer {
    fn default() -> Self {
        Self {
            color: Color::new(0.0, 0.0, 0.0, 15.0),
            offset_x: 0.0,
            offset_y: 4.0,
            blur: 12.0,
            spread: 0.0,
            inset: false,
        }
    }
}

/// Everything the box shadow editor controls.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadowState {
    pub layers: Vec<ShadowLayer>,
    pub corner_radius: f32,
    pub background: Color,
}

impl ShadowState {
    pub fn box_shadows(&self) -> Vec<BoxShadow> {
        self.layers
            .iter()
            .map(|layer| layer.to_box_shadow())
            .collect()
    }
}

/// The two color spaces GPUI can blend a gradient in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Srgb,
    Oklab,
}

impl Space {
    pub fn to_gpui(self) -> ColorSpace {
        match self {
            Space::Srgb => ColorSpace::Srgb,
            Space::Oklab => ColorSpace::Oklab,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Space::Srgb => "sRGB",
            Space::Oklab => "Oklab",
        }
    }
}

/// One color stop. Position is in percent; GPUI wants 0.0–1.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub color: Color,
    pub position: f32,
}

/// Everything the gradient editor controls. GPUI only supports two stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientState {
    pub angle: f32,
    pub stops: [Stop; 2],
    pub space: Space,
}

impl GradientState {
    pub fn to_background(self) -> Background {
        let [from, to] = self.stops;
        linear_gradient(
            self.angle,
            linear_color_stop(from.color.to_hsla(), round(from.position / 100.0, 3)),
            linear_color_stop(to.color.to_hsla(), round(to.position / 100.0, 3)),
        )
        .color_space(self.space.to_gpui())
    }
}

/// Rounds so the generated code shows tidy numbers, and the preview uses the same ones.
pub fn round(value: f32, decimals: i32) -> f32 {
    let factor = 10f32.powi(decimals);
    (value * factor).round() / factor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_is_converted_from_degrees() {
        let color = Color::new(180.0, 50.0, 25.0, 100.0);
        assert_eq!(color.gpui_channels(), [0.5, 0.5, 0.25, 1.0]);
    }

    #[test]
    fn hsv_round_trip() {
        let mut color = Color::new(200.0, 80.0, 40.0, 100.0);
        let (s, v) = color.hsv();
        color.set_hsv(s, v);
        assert!((color.saturation - 80.0).abs() < 0.01);
        assert!((color.lightness - 40.0).abs() < 0.01);
        // Pure white: full value, no saturation.
        let mut white = Color::new(0.0, 0.0, 0.0, 100.0);
        white.set_hsv(0.0, 100.0);
        assert_eq!((white.saturation, white.lightness), (0.0, 100.0));
    }

    #[test]
    fn hex_round_trip() {
        let color = Color::from_hex("#3b82f6").unwrap();
        assert_eq!(color.to_hex(), "#3b82f6");
        assert_eq!(Color::from_hex("fff").unwrap().to_hex(), "#ffffff");
        assert_eq!(Color::from_hex("#00000080").unwrap().to_hex(), "#00000080");
        assert!(Color::from_hex("#12").is_none());
        assert!(Color::from_hex("#zzzzzz").is_none());
    }
}
