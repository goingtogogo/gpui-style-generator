//! GPUI Style Generator: design box shadows and gradients, then copy the GPUI code.

mod app;
mod codegen;
mod highlight;
mod model;
mod presets;
mod text_field;
mod theme;

use std::borrow::Cow;

use gpui::{
    App, Bounds, KeyBinding, QuitMode, WindowBounds, WindowOptions, actions, prelude::*, px, size,
};
use gpui_platform::application;

actions!(style_generator, [Quit]);

/// GPUI can't reach the browser's system fonts, so the app ships its own: Inter for text,
/// JetBrains Mono for numbers and code. IBM Plex Sans is GPUI's built-in web fallback name.
fn load_fonts(cx: &App) {
    let mut fonts = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/InterDisplay-SemiBold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf").as_slice()),
    ];
    if cfg!(target_family = "wasm") {
        fonts.push(Cow::Borrowed(
            include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf").as_slice(),
        ));
    }
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log_error(&format!("failed to load fonts: {error:#}"));
    }
}

#[cfg(target_family = "wasm")]
fn log_error(message: &str) {
    web_sys::console::error_1(&message.into());
}

#[cfg(not(target_family = "wasm"))]
fn log_error(message: &str) {
    eprintln!("{message}");
}

/// Starts the app. Desktop calls this from `main`; the web build calls it from `web/src/main.rs`.
pub fn run() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            load_fonts(cx);
            text_field::bind_keys(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("ctrl-q", Quit, None),
            ]);

            let bounds = Bounds::centered(None, size(px(1240.), px(860.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    focus: true,
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| app::StyleGenerator::new(window, cx)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
