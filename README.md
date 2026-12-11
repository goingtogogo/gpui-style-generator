# >_ GPUI Style Generator

A visual playground for Rust [GPUI](https://github.com/zed-industries/gpui) box shadows and gradients that are ready to paste into the app or your agent.

<https://gpui-style-generator.gngtgg.space>

![GPUI Style Generator: shadow presets and sliders on the left, a sample card, and the generated GPUI code](docs/screenshot.png)

## Run it locally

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

Every number in [GPUI](https://github.com/zed-industries/gpui)'s `hsla()` goes from 0 to 1, including the hue. The tool converts hue degrees for you,
so 180° becomes `0.5`.

[GPUI](https://github.com/zed-industries/gpui) allows only two color stops in a gradient.
