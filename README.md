# >_ GPUI Style Generator

A small tool for designing **box shadows** and **gradients** for [GPUI](https://github.com/zed-industries/gpui),
the Rust UI framework behind the Zed editor.
Move the sliders or type values, watch a sample card change, then copy the GPUI Rust code into your app.

It runs as a desktop app and in the browser:
<https://gpui-style-generator.gngtgg.space>

It is built with GPUI itself, pinned to revision `cb549019fb2982acbfc92f86cf8db6347cf2a188`.

## What it does

- **Box shadow tab.** Every field of GPUI's `BoxShadow`: color, offset X/Y, blur, spread and inset.
  You can stack several shadow layers. You can also set the card's corner radius and background,
  so the preview looks real.
- **Gradient tab.** Everything `linear_gradient` supports: the angle (0° = up, turning clockwise),
  two color stops (color and position 0–100%), and the color space (sRGB or Oklab).
  GPUI allows only **two** color stops.
- **Colors.** A color picker square, hue / saturation / lightness / alpha sliders, or a hex value.
- **Live preview** of a sample card, on a light or dark background.
- **Output.** The exact GPUI Rust code with a **copy** button, and the nearest CSS for reference.
- **Presets.** 11 gradients and 6 shadows (subtle card, raised, modal, inset well, notes card, hard offset).

## Run it on your computer

### Desktop

```sh
export PATH=$HOME/.cargo/bin:$PATH
cargo run
```

The first build downloads GPUI and takes a few minutes. After that it is fast.
You don't need Apple's Metal toolchain: the app uses GPUI's `runtime_shaders` feature.

### Browser

```sh
export PATH=$HOME/.cargo/bin:$PATH
cd web
trunk serve
```

Then open <http://127.0.0.1:8080> in Chrome, Edge or Safari.

The browser version lives in its own `web/` folder, because it needs a nightly Rust toolchain
and special WebAssembly settings (`web/rust-toolchain.toml`, `web/.cargo/config.toml`).

## How to use the code it gives you

1. Pick a preset, or start from the default.
2. Change the values. To type a number, click the box next to a slider.
   Press Enter or Escape, or click somewhere else, when you're done.
3. Press **copy** above the GPUI Rust code.
4. Paste it into your app. The code starts with the `use gpui::...` line it needs.
   Move that line to the top of your file, and add the style calls to your own element. For example:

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

Good to know:

- In GPUI's `hsla()`, every number goes from 0.0 to 1.0, **including hue**. The tool shows hue in degrees
  and converts it for you (180° becomes `0.5`).
- Gradient stop positions are also 0.0–1.0 in code (50% becomes `0.5`).
- The CSS is for reference only. GPUI's shadows and gradients are close to CSS, but not exactly the same.

## Put the web version online (Vercel)

The site is a set of plain files. You build them on your computer and upload them to Vercel.
Vercel doesn't build it, because its servers don't have Rust and Trunk.

**One time:**

1. Install Node.js, which the Vercel tool needs: `brew install node`.
2. Install the Vercel tool: `npm i -g vercel`, then `vercel login`.
3. In the Vercel dashboard, add the domain `gpui-style-generator.gngtgg.space` to the project,
   and add the DNS record Vercel shows you at your domain provider.

**Every time you want to publish:**

```sh
export PATH=$HOME/.cargo/bin:$PATH
cd web
trunk build --release
vercel deploy --prod
```

`web/vercel.json` tells Vercel two things:

- Serve the `dist` folder as it is, with no build step.
- Send two security headers on every page: `Cross-Origin-Opener-Policy: same-origin` and
  `Cross-Origin-Embedder-Policy: require-corp`. The app uses threads in the browser, and browsers
  only allow that with these headers. Without them the page stays on "Loading the editor…".

`web/.vercelignore` makes sure only `dist` and `vercel.json` are uploaded, not the Rust build files.

This setup hasn't been tried on Vercel yet. After the first publish, check that both headers arrive:

```sh
curl -sI https://gpui-style-generator.gngtgg.space/ | grep -i cross-origin
```

You should see two lines, `cross-origin-opener-policy` and `cross-origin-embedder-policy`.
If they're missing, the editor won't start.

## SEO (how search engines and link previews see the site)

The editor is drawn on a canvas, and search engines can't read text inside a canvas.
So `web/index.html` also has normal, readable text: what the tool is, what it can do,
and how to use it. People see this text for a moment while the editor loads, then the editor covers it.
People without JavaScript see it too, with a note that the tool needs JavaScript.

What is in place:

| What | Where | Why |
| --- | --- | --- |
| Page title and description | `web/index.html` | What Google shows in search results |
| Readable page text, with a heading | `web/index.html` | Gives search engines something to read and rank |
| Canonical link | `web/index.html` | Tells search engines the one true address of the page |
| Link preview tags (Open Graph, Twitter) | `web/index.html` | Title, text and picture when someone shares the link in Slack, X, LinkedIn, Telegram… |
| Structured data (JSON-LD, "WebApplication") | `web/index.html` | Tells Google this is a free web app for developers |
| `robots.txt` | `web/robots.txt` | Lets search engines visit every page, and points them to the sitemap |
| `sitemap.xml` | `web/sitemap.xml` | Lists the page for search engines |
| Icon | `web/favicon.svg` | The `>_` icon in the browser tab |

What you need to do:

1. **Add the preview picture.** Save it as `web/og-image.png`, 1200 × 630 pixels.
   The web build fails until this file is there.
2. **If the address changes**, update it in three files: `web/index.html` (it appears several times),
   `web/robots.txt` and `web/sitemap.xml`.
3. **After the first publish**, add the site to [Google Search Console](https://search.google.com/search-console)
   and submit `https://gpui-style-generator.gngtgg.space/sitemap.xml`. That helps Google find it sooner.
4. **Check the link preview** by pasting the address into a Slack or Telegram message,
   or into <https://www.opengraph.xyz>.

## Project layout

| Path | What it is |
| --- | --- |
| `src/model.rs` | The values you edit, and how they turn into GPUI types |
| `src/codegen.rs` | Writes the Rust and CSS text (with tests) |
| `src/presets.rs` | The ready-made shadows and gradients |
| `src/app.rs` | The window: tabs, sliders, color picker, preview, output |
| `src/text_field.rs` | A small text box for typing values (based on GPUI's `input.rs` example) |
| `src/highlight.rs` | Colors the generated code |
| `src/theme.rs` | The tool's own colors and fonts, taken from engineering-notes.gngtgg.space |
| `web/` | The browser version: page, SEO files, Trunk and Vercel settings |
| `assets/fonts/` | Inter and Inter Display (text), JetBrains Mono (numbers and code), IBM Plex Sans (GPUI's backup font in the browser). All under the SIL Open Font License |

Run the tests with `cargo test`.
