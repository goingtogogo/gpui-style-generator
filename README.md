# >_ GPUI Style Generator

Design box shadows and gradients for [GPUI](https://github.com/zed-industries/gpui) apps, then copy the Rust code.

**Try it in your browser:** <https://gpui-style-generator.gngtgg.space>

![GPUI Style Generator: shadow presets and sliders on the left, a sample card, and the generated GPUI code](docs/screenshot.png)

## Features

- **Box shadows:** stack several layers, and set the color, offset, blur, spread and inset for each one.
- **Gradients:** set the angle, two color stops and the color space (sRGB or Oklab).
- **Colors:** use a color picker, sliders or a hex value.
- **Live preview** on a light or dark background.
- **Presets** to start from: 6 shadows and 11 gradients.
- **Copy** the GPUI Rust code. The nearest CSS is shown too.

## Run it locally

You need [Rust](https://rustup.rs). The first build takes a few minutes.

Desktop app:

```sh
cargo run
```

In the browser (needs [Trunk](https://trunkrs.dev)):

```sh
cd web
trunk serve
```

Then open <http://127.0.0.1:8080>.

## Using the code

The tool gives you code like this. Add the style calls to your own element:

```rust
use gpui::{BoxShadow, hsla, px};

div()
    .rounded(px(12.))
    .bg(hsla(0., 0., 1., 1.))
    .shadow(vec![
        BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.1))
            .blur_radius(px(6.))
            .spread_radius(px(-1.)),
    ])
```

Every number in GPUI's `hsla()` goes from 0 to 1, including the hue. The tool converts hue degrees for you,
so 180° becomes `0.5`.

Built with GPUI at revision `cb549019`. GPUI allows only two color stops in a gradient.
