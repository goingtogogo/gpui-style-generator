#![no_main]

use wasm_bindgen::prelude::wasm_bindgen;

// The browser calls this when the page loads, instead of `main`.
#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_style_generator::run();
}
