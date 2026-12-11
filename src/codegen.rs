//! Turns the editor values into text: GPUI Rust code to paste, and a CSS line for reference.

use crate::model::{Color, GradientState, ShadowState, Space, round};

/// Prints a number for CSS: `4`, `0.5`, `-2`.
fn css_num(value: f32) -> String {
    // Rounding a tiny negative (offset -0.0004 → -0.0) would otherwise print "-0".
    let value = if value == 0.0 { 0.0 } else { value };
    format!("{value}")
}

/// Prints a number as a Rust float: `4.`, `0.5`, `-2.`.
fn num(value: f32) -> String {
    // `px(4)` doesn't compile because px takes an f32, so whole numbers need the dot.
    let text = css_num(value);
    if text.contains('.') { text } else { text + "." }
}

fn rust_hsla(color: Color) -> String {
    let [h, s, l, a] = color.gpui_channels();
    format!("hsla({}, {}, {}, {})", num(h), num(s), num(l), num(a))
}

fn css_hsla(color: Color) -> String {
    format!(
        "hsl({}deg {}% {}% / {})",
        css_num(round(color.hue, 1)),
        css_num(round(color.saturation, 1)),
        css_num(round(color.lightness, 1)),
        css_num(round(color.alpha / 100.0, 3))
    )
}

pub fn shadow_rust(state: &ShadowState) -> String {
    let mut out = String::from("use gpui::{BoxShadow, hsla, px};\n\n");
    out += "div()\n";
    out += &format!("    .rounded(px({}))\n", num(round(state.corner_radius, 3)));
    out += &format!("    .bg({})\n", rust_hsla(state.background));
    if state.layers.is_empty() {
        out += "    .shadow(vec![])\n";
        return out;
    }
    out += "    .shadow(vec![\n";
    for layer in &state.layers {
        out += &format!(
            "        BoxShadow::new(px({}), px({}), {})",
            num(round(layer.offset_x, 3)),
            num(round(layer.offset_y, 3)),
            rust_hsla(layer.color)
        );
        // Only print builder calls that change something from BoxShadow::new's defaults.
        if layer.blur != 0.0 {
            out += &format!(
                "\n            .blur_radius(px({}))",
                num(round(layer.blur, 3))
            );
        }
        if layer.spread != 0.0 {
            out += &format!(
                "\n            .spread_radius(px({}))",
                num(round(layer.spread, 3))
            );
        }
        if layer.inset {
            out += "\n            .inset()";
        }
        out += ",\n";
    }
    out += "    ])\n";
    out
}

pub fn shadow_css(state: &ShadowState) -> String {
    let layers: Vec<String> = state
        .layers
        .iter()
        .map(|layer| {
            format!(
                "{}{}px {}px {}px {}px {}",
                if layer.inset { "inset " } else { "" },
                css_num(round(layer.offset_x, 3)),
                css_num(round(layer.offset_y, 3)),
                css_num(round(layer.blur, 3)),
                css_num(round(layer.spread, 3)),
                css_hsla(layer.color)
            )
        })
        .collect();
    let shadow = if layers.is_empty() {
        "none".to_string()
    } else {
        layers.join(",\n            ")
    };
    format!(
        "border-radius: {}px;\nbackground: {};\nbox-shadow: {};",
        css_num(round(state.corner_radius, 3)),
        css_hsla(state.background),
        shadow
    )
}

pub fn gradient_rust(state: &GradientState) -> String {
    let [from, to] = state.stops;
    let mut out =
        String::from("use gpui::{ColorSpace, hsla, linear_color_stop, linear_gradient};\n\n");
    out += "div().bg(\n";
    out += &format!(
        "    linear_gradient(\n        {},\n",
        num(round(state.angle, 1))
    );
    for stop in [from, to] {
        out += &format!(
            "        linear_color_stop({}, {}),\n",
            rust_hsla(stop.color),
            num(round(stop.position / 100.0, 3))
        );
    }
    out += "    )\n";
    let space = match state.space {
        Space::Srgb => "Srgb",
        Space::Oklab => "Oklab",
    };
    out += &format!("    .color_space(ColorSpace::{space}),\n)\n");
    out
}

pub fn gradient_css(state: &GradientState) -> String {
    let [from, to] = state.stops;
    let space = match state.space {
        Space::Srgb => "",
        Space::Oklab => "in oklab ",
    };
    format!(
        "background: linear-gradient({space}{}deg, {} {}%, {} {}%);",
        css_num(round(state.angle, 1)),
        css_hsla(from.color),
        css_num(round(from.position, 1)),
        css_hsla(to.color),
        css_num(round(to.position, 1))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ShadowLayer, Stop};

    #[test]
    fn numbers() {
        assert_eq!(num(4.0), "4.");
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(round(-0.0004, 3)), "0.");
        assert_eq!(css_num(round(-0.0004, 3)), "0");
    }

    fn layer(inset: bool) -> ShadowLayer {
        ShadowLayer {
            color: Color::new(0.0, 0.0, 0.0, 10.0),
            offset_x: 0.0,
            offset_y: 4.0,
            blur: 6.0,
            spread: -1.0,
            inset,
        }
    }

    #[test]
    fn numbers_look_like_rust_floats() {
        assert_eq!(num(4.0), "4.");
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(-2.0), "-2.");
        assert_eq!(num(-0.0), "0.");
    }

    #[test]
    fn shadow_code_with_several_layers() {
        let state = ShadowState {
            layers: vec![layer(false), layer(true)],
            corner_radius: 12.0,
            background: Color::new(0.0, 0.0, 100.0, 100.0),
        };
        let code = shadow_rust(&state);
        assert!(code.contains(".rounded(px(12.))"));
        assert!(code.contains(".bg(hsla(0., 0., 1., 1.))"));
        assert_eq!(
            code.matches("BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.1))")
                .count(),
            2
        );
        assert_eq!(code.matches(".inset()").count(), 1);
        assert!(code.contains(".blur_radius(px(6.))"));
        assert!(code.contains(".spread_radius(px(-1.))"));

        let css = shadow_css(&state);
        assert!(css.contains("box-shadow: 0px 4px 6px -1px hsl(0deg 0% 0% / 0.1),"));
        assert!(css.contains("inset 0px 4px 6px -1px"));
    }

    #[test]
    fn zero_blur_and_spread_are_left_out() {
        let mut flat = layer(false);
        flat.blur = 0.0;
        flat.spread = 0.0;
        let state = ShadowState {
            layers: vec![flat],
            corner_radius: 0.0,
            background: Color::new(0.0, 0.0, 100.0, 100.0),
        };
        let code = shadow_rust(&state);
        assert!(!code.contains("blur_radius"));
        assert!(!code.contains("spread_radius"));
    }

    #[test]
    fn gradient_code_in_both_color_spaces() {
        let mut state = GradientState {
            angle: 135.0,
            stops: [
                Stop {
                    color: Color::new(180.0, 100.0, 50.0, 100.0),
                    position: 0.0,
                },
                Stop {
                    color: Color::new(270.0, 100.0, 50.0, 100.0),
                    position: 75.0,
                },
            ],
            space: Space::Srgb,
        };
        let code = gradient_rust(&state);
        assert!(code.contains("        135.,\n"));
        assert!(code.contains("linear_color_stop(hsla(0.5, 1., 0.5, 1.), 0.)"));
        assert!(code.contains("linear_color_stop(hsla(0.75, 1., 0.5, 1.), 0.75)"));
        assert!(code.contains("ColorSpace::Srgb"));
        assert_eq!(
            gradient_css(&state),
            "background: linear-gradient(135deg, hsl(180deg 100% 50% / 1) 0%, hsl(270deg 100% 50% / 1) 75%);"
        );

        state.space = Space::Oklab;
        assert!(gradient_rust(&state).contains("ColorSpace::Oklab"));
        assert!(gradient_css(&state).starts_with("background: linear-gradient(in oklab 135deg"));
    }
}
