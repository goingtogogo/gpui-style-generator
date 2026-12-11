//! Ready-made starting points that load into the editors.

use crate::model::{Color, GradientState, ShadowLayer, ShadowState, Space, Stop};

const WHITE: Color = Color::new(0.0, 0.0, 100.0, 100.0);

fn layer(x: f32, y: f32, blur: f32, spread: f32, color: Color, inset: bool) -> ShadowLayer {
    ShadowLayer {
        color,
        offset_x: x,
        offset_y: y,
        blur,
        spread,
        inset,
    }
}

fn black(alpha: f32) -> Color {
    Color::new(0.0, 0.0, 0.0, alpha)
}

fn hex(text: &str) -> Color {
    Color::from_hex(text).expect("preset colors are valid hex")
}

pub fn shadow_presets() -> Vec<(&'static str, ShadowState)> {
    let card = |radius: f32, layers: Vec<ShadowLayer>| ShadowState {
        layers,
        corner_radius: radius,
        background: WHITE,
    };
    vec![
        (
            "Subtle card",
            card(
                8.0,
                vec![
                    layer(0.0, 1.0, 3.0, 0.0, black(10.0), false),
                    layer(0.0, 1.0, 2.0, -1.0, black(10.0), false),
                ],
            ),
        ),
        (
            "Raised",
            card(
                12.0,
                vec![
                    layer(0.0, 4.0, 6.0, -1.0, black(10.0), false),
                    layer(0.0, 2.0, 4.0, -2.0, black(10.0), false),
                ],
            ),
        ),
        (
            "Modal",
            card(
                16.0,
                vec![layer(0.0, 25.0, 50.0, -12.0, black(25.0), false)],
            ),
        ),
        (
            "Inset well",
            ShadowState {
                layers: vec![layer(0.0, 2.0, 4.0, 0.0, black(12.0), true)],
                corner_radius: 8.0,
                background: Color::new(220.0, 14.0, 96.0, 100.0),
            },
        ),
        (
            // The card shadow from engineering-notes.gngtgg.space.
            "Notes card",
            card(
                12.0,
                vec![
                    layer(0.0, 12.5, 17.5, 0.0, hex("#ffffff80"), true),
                    layer(0.0, -1.875, 1.875, 0.0, hex("#13136c0a"), true),
                    layer(0.0, -3.75, 0.312, 0.0, hex("#13136d0a"), true),
                    layer(0.0, 12.0, 16.0, 0.0, hex("#12078f0a"), false),
                    layer(0.0, 1.25, 2.5, 0.0, hex("#0e094814"), false),
                    layer(0.0, 0.0, 0.0, 1.0, hex("#0e09480a"), false),
                ],
            ),
        ),
        (
            "Hard offset",
            card(4.0, vec![layer(6.0, 6.0, 0.0, 0.0, black(100.0), false)]),
        ),
    ]
}

fn gradient(angle: f32, from: (f32, f32, f32), to: (f32, f32, f32), space: Space) -> GradientState {
    let stop = |(h, s, l): (f32, f32, f32), position| Stop {
        color: Color::new(h, s, l, 100.0),
        position,
    };
    GradientState {
        angle,
        stops: [stop(from, 0.0), stop(to, 100.0)],
        space,
    }
}

pub fn gradient_presets() -> Vec<(&'static str, GradientState)> {
    vec![
        (
            "Sunset",
            gradient(
                135.0,
                (14.0, 100.0, 60.0),
                (330.0, 81.0, 60.0),
                Space::Oklab,
            ),
        ),
        (
            "Ocean",
            gradient(
                180.0,
                (190.0, 90.0, 50.0),
                (224.0, 76.0, 40.0),
                Space::Oklab,
            ),
        ),
        (
            "Forest",
            gradient(135.0, (142.0, 70.0, 45.0), (172.0, 66.0, 30.0), Space::Srgb),
        ),
        (
            "Grape",
            gradient(90.0, (271.0, 81.0, 56.0), (293.0, 69.0, 49.0), Space::Oklab),
        ),
        (
            "Peach",
            gradient(45.0, (27.0, 96.0, 75.0), (350.0, 89.0, 80.0), Space::Srgb),
        ),
        (
            "Midnight",
            gradient(180.0, (230.0, 35.0, 20.0), (250.0, 45.0, 8.0), Space::Srgb),
        ),
        (
            "Mint",
            gradient(90.0, (160.0, 84.0, 80.0), (199.0, 89.0, 78.0), Space::Oklab),
        ),
        (
            "Fire",
            gradient(0.0, (0.0, 85.0, 50.0), (45.0, 100.0, 55.0), Space::Oklab),
        ),
        (
            "Steel",
            gradient(180.0, (215.0, 16.0, 75.0), (215.0, 25.0, 35.0), Space::Srgb),
        ),
        (
            "Blue to yellow",
            gradient(
                90.0,
                (240.0, 100.0, 50.0),
                (60.0, 100.0, 50.0),
                Space::Oklab,
            ),
        ),
        (
            "Hard split",
            GradientState {
                angle: 90.0,
                stops: [
                    Stop {
                        color: Color::new(217.0, 91.0, 60.0, 100.0),
                        position: 50.0,
                    },
                    Stop {
                        color: Color::new(0.0, 84.0, 60.0, 100.0),
                        position: 50.0,
                    },
                ],
                space: Space::Srgb,
            },
        ),
    ]
}
