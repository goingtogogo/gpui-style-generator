//! The main window: tabs, editors with sliders, live preview, generated code and presets.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Background, Bounds, ClipboardItem, Context, DispatchPhase, Div, ElementId, Entity,
    Focusable, FontWeight, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point,
    SharedString, Stateful, StyledText, Subscription, TouchDragEvent, TouchPhase, Window, canvas,
    div, hsla, linear_color_stop, linear_gradient, prelude::*, px, relative, rgb,
};

use crate::codegen;
use crate::highlight::{Lang, highlight};
use crate::model::{Color, GradientState, ShadowState, Space, Stop};
use crate::presets;
use crate::text_field::{TextField, TextFieldEvent};
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Shadow,
    Gradient,
}

/// Which color a color control changes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum ColorTarget {
    Layer(usize),
    CardBackground,
    Stop(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Channel {
    Hue,
    Saturation,
    Lightness,
    Alpha,
}

/// Every number the user can change. Used as the key for sliders and typed values.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Param {
    Color(ColorTarget, Channel),
    OffsetX(usize),
    OffsetY(usize),
    Blur(usize),
    Spread(usize),
    CornerRadius,
    Angle,
    StopPosition(usize),
}

impl Param {
    fn slider_range(self) -> (f32, f32) {
        match self {
            Param::Color(_, Channel::Hue) | Param::Angle => (0.0, 360.0),
            Param::Color(..) | Param::StopPosition(_) => (0.0, 100.0),
            Param::OffsetX(_) | Param::OffsetY(_) | Param::Spread(_) => (-50.0, 50.0),
            Param::Blur(_) => (0.0, 100.0),
            Param::CornerRadius => (0.0, 64.0),
        }
    }

    /// Typed values may go past the slider's ends, but not past these.
    fn typed_range(self) -> (f32, f32) {
        match self {
            Param::OffsetX(_) | Param::OffsetY(_) | Param::Spread(_) => (-500.0, 500.0),
            Param::Blur(_) | Param::CornerRadius => (0.0, 500.0),
            other => other.slider_range(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Param::Color(_, Channel::Hue) => "Hue",
            Param::Color(_, Channel::Saturation) => "Saturation",
            Param::Color(_, Channel::Lightness) => "Lightness",
            Param::Color(_, Channel::Alpha) => "Alpha",
            Param::OffsetX(_) => "Offset X",
            Param::OffsetY(_) => "Offset Y",
            Param::Blur(_) => "Blur",
            Param::Spread(_) => "Spread",
            Param::CornerRadius => "Corner radius",
            Param::Angle => "Angle",
            Param::StopPosition(_) => "Position",
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Param::Color(_, Channel::Hue) | Param::Angle => "°",
            Param::Color(..) | Param::StopPosition(_) => "%",
            _ => "px",
        }
    }
}

/// Something the mouse can drag: a slider, or the saturation/brightness square of a picker.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Drag {
    Slider(Param),
    Picker(ColorTarget),
}

impl Drag {
    fn element_id(self) -> ElementId {
        ElementId::Name(SharedString::from(format!("{self:?}")))
    }
}

/// What the shared text field is currently editing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EditTarget {
    Number(Param),
    Hex(ColorTarget),
}

/// Below this window width the panels stack in one column, for phones.
const NARROW: f32 = 760.;

pub struct StyleGenerator {
    tab: Tab,
    shadow: ShadowState,
    selected_layer: usize,
    gradient: GradientState,
    dark_stage: bool,
    copied: Option<&'static str>,
    narrow: bool,
    dragging: Option<Drag>,
    // Bounds are only known after painting, but clicks need them to compute a value.
    drag_bounds: Rc<RefCell<HashMap<Drag, Bounds<Pixels>>>>,
    editing: Option<EditTarget>,
    field: Entity<TextField>,
    _subscriptions: Vec<Subscription>,
}

impl StyleGenerator {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(TextField::new);
        let focus = field.read(cx).focus_handle(cx);
        let subscriptions = vec![
            cx.subscribe_in(&field, window, |this, _, event, _, cx| match event {
                TextFieldEvent::Changed(text) => this.apply_text(text, cx),
                TextFieldEvent::Done => this.stop_editing(cx),
            }),
            cx.on_blur(&focus, window, |this, _, cx| this.stop_editing(cx)),
        ];
        Self {
            tab: Tab::Shadow,
            shadow: presets::shadow_presets()[1].1.clone(),
            selected_layer: 0,
            gradient: presets::gradient_presets()[0].1,
            dark_stage: false,
            copied: None,
            narrow: false,
            dragging: None,
            drag_bounds: Rc::default(),
            editing: None,
            field,
            _subscriptions: subscriptions,
        }
    }

    fn color(&self, target: ColorTarget) -> Color {
        match target {
            ColorTarget::Layer(i) => self.shadow.layers[i].color,
            ColorTarget::CardBackground => self.shadow.background,
            ColorTarget::Stop(i) => self.gradient.stops[i].color,
        }
    }

    fn color_mut(&mut self, target: ColorTarget) -> &mut Color {
        self.copied = None;
        match target {
            ColorTarget::Layer(i) => &mut self.shadow.layers[i].color,
            ColorTarget::CardBackground => &mut self.shadow.background,
            ColorTarget::Stop(i) => &mut self.gradient.stops[i].color,
        }
    }

    fn get(&self, param: Param) -> f32 {
        match param {
            Param::Color(target, channel) => {
                let color = self.color(target);
                match channel {
                    Channel::Hue => color.hue,
                    Channel::Saturation => color.saturation,
                    Channel::Lightness => color.lightness,
                    Channel::Alpha => color.alpha,
                }
            }
            Param::OffsetX(i) => self.shadow.layers[i].offset_x,
            Param::OffsetY(i) => self.shadow.layers[i].offset_y,
            Param::Blur(i) => self.shadow.layers[i].blur,
            Param::Spread(i) => self.shadow.layers[i].spread,
            Param::CornerRadius => self.shadow.corner_radius,
            Param::Angle => self.gradient.angle,
            Param::StopPosition(i) => self.gradient.stops[i].position,
        }
    }

    fn set(&mut self, param: Param, value: f32) {
        let (min, max) = param.typed_range();
        let value = value.clamp(min, max);
        self.copied = None;
        match param {
            Param::Color(target, channel) => {
                let color = self.color_mut(target);
                match channel {
                    Channel::Hue => color.hue = value,
                    Channel::Saturation => color.saturation = value,
                    Channel::Lightness => color.lightness = value,
                    Channel::Alpha => color.alpha = value,
                }
            }
            Param::OffsetX(i) => self.shadow.layers[i].offset_x = value,
            Param::OffsetY(i) => self.shadow.layers[i].offset_y = value,
            Param::Blur(i) => self.shadow.layers[i].blur = value,
            Param::Spread(i) => self.shadow.layers[i].spread = value,
            Param::CornerRadius => self.shadow.corner_radius = value,
            Param::Angle => self.gradient.angle = value,
            Param::StopPosition(i) => self.gradient.stops[i].position = value,
        }
    }

    fn start_editing(&mut self, target: EditTarget, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = Some(target);
        let text = match target {
            EditTarget::Number(param) => format_value(self.get(param)),
            EditTarget::Hex(color) => self.color(color).to_hex(),
        };
        self.field
            .update(cx, |field, cx| field.set_text(text, window, cx));
        window.focus(&self.field.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    fn apply_text(&mut self, text: &str, cx: &mut Context<Self>) {
        match self.editing {
            Some(EditTarget::Number(param)) => {
                if let Ok(value) = text.trim().parse::<f32>() {
                    self.set(param, value);
                }
            }
            Some(EditTarget::Hex(target)) => {
                if let Some(color) = Color::from_hex(text) {
                    // Greys have no hue; keep the old one so the hue slider doesn't jump to 0.
                    let old_hue = self.color(target).hue;
                    let hue = if color.saturation == 0.0 {
                        old_hue
                    } else {
                        color.hue
                    };
                    *self.color_mut(target) = Color { hue, ..color };
                }
            }
            None => {}
        }
        cx.notify();
    }

    fn stop_editing(&mut self, cx: &mut Context<Self>) {
        if self.editing.take().is_some() {
            cx.notify();
        }
    }

    fn drag_to(&mut self, drag: Drag, position: Point<Pixels>) {
        let Some(bounds) = self.drag_bounds.borrow().get(&drag).copied() else {
            return;
        };
        // Slider thumbs stay inside the track (as on iOS), so their centers travel a shorter distance.
        let inset = match drag {
            Drag::Slider(_) => THUMB / 2.0,
            Drag::Picker(_) => 0.0,
        };
        let width = (bounds.size.width - px(2.0 * inset)).max(px(1.));
        let x = ((position.x - bounds.left() - px(inset)) / width).clamp(0.0, 1.0);
        let y = ((position.y - bounds.top()) / bounds.size.height.max(px(1.))).clamp(0.0, 1.0);
        match drag {
            Drag::Slider(param) => {
                let (min, max) = param.slider_range();
                self.set(param, (min + x * (max - min)).round());
            }
            Drag::Picker(target) => {
                self.color_mut(target).set_hsv(x * 100.0, (1.0 - y) * 100.0);
            }
        }
    }

    /// Makes an element start a drag on mouse down and remember its bounds.
    fn draggable(
        &self,
        element: Stateful<Div>,
        drag: Drag,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let store = self.drag_bounds.clone();
        let view = cx.entity().downgrade();
        element
            .child(
                canvas(
                    move |bounds, _, _| {
                        store.borrow_mut().insert(drag, bounds);
                    },
                    move |bounds, _, window, _| {
                        window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                            if phase != DispatchPhase::Bubble
                                || !bounds.contains(&event.start_position)
                            {
                                return;
                            }
                            // Claiming the drag makes a finger move this control instead of scrolling the page.
                            if event.phase == TouchPhase::Started {
                                window.prevent_default();
                            }
                            view.update(cx, |this, cx| {
                                this.drag_to(drag, event.position);
                                cx.notify();
                            })
                            .ok();
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.dragging = Some(drag);
                    this.drag_to(drag, event.position);
                    cx.notify();
                }),
            )
    }

    fn slider(&self, param: Param, cx: &mut Context<Self>) -> Div {
        let (min, max) = param.slider_range();
        let fraction = ((self.get(param) - min) / (max - min)).clamp(0.0, 1.0);

        // Like iOS: number sliders are a thin filled track, color sliders a capsule
        // showing the range with a ring thumb filled with the current color.
        let (rail, knob) = match param {
            Param::Color(target, channel) => {
                let color = self.color(target);
                let rail = match channel {
                    Channel::Hue => hue_rainbow(),
                    _ => div()
                        .h(px(THUMB))
                        .rounded_full()
                        .shadow(hairline())
                        .bg(channel_gradient(color, channel)),
                };
                let fill = match channel {
                    Channel::Hue => Color::new(color.hue, 100.0, 50.0, 100.0),
                    _ => color,
                };
                (rail, color_thumb(fill))
            }
            _ => {
                let rail = div()
                    .relative()
                    .h(px(4.))
                    .rounded_full()
                    .bg(rgb(SLATE_200))
                    .child(
                        // The fill may end a few pixels off the thumb's center; the thumb covers it.
                        div()
                            .absolute()
                            .h_full()
                            .rounded_full()
                            .w(relative(fraction))
                            .bg(rgb(IRIS_600)),
                    );
                (rail, thumb())
            }
        };

        let track = div()
            .id(Drag::Slider(param).element_id())
            .relative()
            .flex_1()
            .h(px(THUMB))
            .flex()
            .flex_col()
            .justify_center()
            .cursor_pointer()
            .child(rail)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(THUMB / 2.0))
                    .right(px(THUMB / 2.0))
                    .child(knob.top_0().left(relative(fraction))),
            );

        let value = format!("{}{}", format_value(self.get(param)), param.unit());
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(label(param.label()))
            .child(self.draggable(track, Drag::Slider(param), cx))
            .child(self.value_box(EditTarget::Number(param), value, px(68.), cx))
    }

    /// Shows a value; click it to type a new one.
    fn value_box(
        &self,
        target: EditTarget,
        text: String,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let id = ElementId::Name(format!("value-{target:?}").into());
        let base = div()
            .id(id)
            .w(width)
            .h(px(26.))
            .px_2()
            .flex()
            .items_center()
            .rounded(px(4.))
            .font_family(MONO_FONT)
            .font_weight(FontWeight::MEDIUM)
            .text_xs()
            .text_color(rgb(SLATE_800));
        // Styled like the notes site's inline `code`; while typing it takes the site's "current" colors.
        if self.editing == Some(target) {
            base.bg(rgb(IRIS_200))
                .text_color(rgb(IRIS_1000))
                .child(self.field.clone())
        } else {
            base.bg(rgb(SLATE_100))
                .cursor_text()
                .child(text)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| this.start_editing(target, window, cx)),
                )
        }
    }

    /// Saturation goes left to right and brightness bottom to top, like browser color pickers.
    fn picker(&self, target: ColorTarget, cx: &mut Context<Self>) -> Stateful<Div> {
        let color = self.color(target);
        let (saturation, value) = color.hsv();
        let pure_hue = Color::new(color.hue, 100.0, 50.0, 100.0).to_hsla();
        let square = div()
            .id(Drag::Picker(target).element_id())
            .relative()
            .w_full()
            .h(px(140.))
            .rounded(px(8.))
            .cursor_crosshair()
            .bg(linear_gradient(
                90.,
                linear_color_stop(gpui::white(), 0.),
                linear_color_stop(pure_hue, 1.),
            ))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(px(8.))
                    .shadow(hairline())
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(hsla(0., 0., 0., 0.), 0.),
                        linear_color_stop(hsla(0., 0., 0., 1.), 1.),
                    )),
            )
            .child(
                color_thumb(color)
                    .left(relative(saturation / 100.0))
                    .top(relative(1.0 - value / 100.0))
                    .mt(px(-THUMB / 2.0)),
            );
        self.draggable(square, Drag::Picker(target), cx)
    }

    fn color_editor(&self, title: &str, target: ColorTarget, cx: &mut Context<Self>) -> Div {
        let color = self.color(target);
        section(title)
            .child(self.picker(target, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(label("Hex"))
                    .child(
                        div()
                            .size(px(26.))
                            .rounded(px(6.))
                            .shadow(hairline())
                            .bg(color.to_hsla()),
                    )
                    .child(self.value_box(EditTarget::Hex(target), color.to_hex(), px(110.), cx)),
            )
            .child(self.slider(Param::Color(target, Channel::Hue), cx))
            .child(self.slider(Param::Color(target, Channel::Saturation), cx))
            .child(self.slider(Param::Color(target, Channel::Lightness), cx))
            .child(self.slider(Param::Color(target, Channel::Alpha), cx))
    }

    fn shadow_controls(&self, cx: &mut Context<Self>) -> Div {
        let mut layer_chips = div().flex().flex_wrap().gap_2();
        for index in 0..self.shadow.layers.len() {
            let selected = index == self.selected_layer;
            layer_chips = layer_chips.child(
                chip(
                    format!("layer-{index}"),
                    format!("Layer {}", index + 1),
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_layer = index;
                    cx.notify();
                })),
            );
        }
        layer_chips = layer_chips.child(button("add-layer", "+ Add layer").on_click(cx.listener(
            |this, _, _, cx| {
                let copy = this
                    .shadow
                    .layers
                    .get(this.selected_layer)
                    .copied()
                    .unwrap_or_default();
                this.shadow.layers.push(copy);
                this.selected_layer = this.shadow.layers.len() - 1;
                this.copied = None;
                cx.notify();
            },
        )));

        let mut column = div().flex().flex_col().gap_6().child(
            section("Shadow layers").child(layer_chips).child(
                div()
                    .child(note("gpui takes a list of shadows (.shadow(vec![...]))."))
                    .child(note("The first layer is drawn on top.")),
            ),
        );

        if let Some(layer) = self.shadow.layers.get(self.selected_layer).copied() {
            let index = self.selected_layer;
            let inset_label = if layer.inset { "✓ Inset" } else { "Inset" };
            column = column
                .child(
                    section(&format!("Layer {} geometry", index + 1))
                        .child(self.slider(Param::OffsetX(index), cx))
                        .child(self.slider(Param::OffsetY(index), cx))
                        .child(self.slider(Param::Blur(index), cx))
                        .child(self.slider(Param::Spread(index), cx))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(toggle("inset", inset_label, layer.inset).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        let layer = &mut this.shadow.layers[index];
                                        layer.inset = !layer.inset;
                                        this.copied = None;
                                        cx.notify();
                                    }),
                                ))
                                .child(button("remove-layer", "Remove layer").on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.shadow.layers.remove(index);
                                        this.selected_layer = index.saturating_sub(1);
                                        this.copied = None;
                                        cx.notify();
                                    }),
                                )),
                        ),
                )
                .child(self.color_editor(
                    &format!("Layer {} color", index + 1),
                    ColorTarget::Layer(index),
                    cx,
                ));
        } else {
            column = column.child(note("No shadow layers. Add one to start."));
        }

        column
            .child(section("Card").child(self.slider(Param::CornerRadius, cx)))
            .child(self.color_editor("Card background", ColorTarget::CardBackground, cx))
    }

    fn shadow_preview(&self) -> AnyElement {
        div()
            .w(px(if self.narrow { 200. } else { 280. }))
            .h(px(if self.narrow { 130. } else { 180. }))
            .rounded(px(self.shadow.corner_radius))
            .bg(self.shadow.background.to_hsla())
            .shadow(self.shadow.box_shadows())
            .p_5()
            .text_color(card_text_color(self.shadow.background))
            .child(
                div()
                    .text_lg()
                    .font_weight(BUTTON_WEIGHT)
                    .child("sample card"),
            )
            .into_any_element()
    }

    fn gradient_controls(&self, cx: &mut Context<Self>) -> Div {
        let current = self.gradient.space;
        let mut spaces = div().flex().gap_2();
        for space in [Space::Srgb, Space::Oklab] {
            spaces = spaces.child(
                chip(
                    format!("space-{}", space.label()),
                    space.label(),
                    space == current,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.gradient.space = space;
                    this.copied = None;
                    cx.notify();
                })),
            );
        }
        let swap = button("swap", "Swap stops").on_click(cx.listener(|this, _, _, cx| {
            let [a, b] = this.gradient.stops;
            this.gradient.stops = [
                Stop {
                    color: b.color,
                    position: a.position,
                },
                Stop {
                    color: a.color,
                    position: b.position,
                },
            ];
            this.copied = None;
            cx.notify();
        }));

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(section("Direction").child(self.slider(Param::Angle, cx)))
            .child(section("Color space").child(spaces))
            .child(note(
                "GPUI's linear_gradient supports exactly two color stops.",
            ))
            .child(self.color_editor("Stop 1 (start) color", ColorTarget::Stop(0), cx))
            .child(section("Stop 1 position").child(self.slider(Param::StopPosition(0), cx)))
            .child(self.color_editor("Stop 2 (end) color", ColorTarget::Stop(1), cx))
            .child(
                section("Stop 2 position")
                    .child(self.slider(Param::StopPosition(1), cx))
                    .child(div().flex().child(swap)),
            )
    }

    fn gradient_preview(&self) -> AnyElement {
        div()
            .w(px(if self.narrow { 200. } else { 280. }))
            .h(px(if self.narrow { 130. } else { 180. }))
            .rounded(px(12.))
            .bg(self.gradient.to_background())
            .shadow(card_shadow())
            .p_5()
            .flex()
            .items_end()
            .text_color(card_text_color(self.gradient.stops[0].color))
            .text_lg()
            .font_weight(BUTTON_WEIGHT)
            .child("sample card")
            .into_any_element()
    }

    fn presets(&self, cx: &mut Context<Self>) -> Div {
        let mut grid = div().flex().flex_wrap().gap_2();
        match self.tab {
            Tab::Shadow => {
                for (index, (name, state)) in presets::shadow_presets().into_iter().enumerate() {
                    let swatch = div()
                        .size(px(24.))
                        .rounded(px((state.corner_radius / 2.0).min(8.0)))
                        .bg(state.background.to_hsla())
                        .shadow(state.box_shadows());
                    let selected = state == self.shadow;
                    grid = grid.child(
                        preset_tile(format!("shadow-preset-{index}"), name, selected, swatch)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.shadow = state.clone();
                                this.selected_layer = 0;
                                this.copied = None;
                                cx.notify();
                            })),
                    );
                }
            }
            Tab::Gradient => {
                for (index, (name, state)) in presets::gradient_presets().into_iter().enumerate() {
                    let swatch = div()
                        .size(px(24.))
                        .rounded(px(6.))
                        .bg(state.to_background());
                    let selected = state == self.gradient;
                    grid = grid.child(
                        preset_tile(format!("gradient-preset-{index}"), name, selected, swatch)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.gradient = state;
                                this.copied = None;
                                cx.notify();
                            })),
                    );
                }
            }
        }
        section("Presets").child(grid)
    }

    fn output(&self, cx: &mut Context<Self>) -> Div {
        let (rust, css) = match self.tab {
            Tab::Shadow => (
                codegen::shadow_rust(&self.shadow),
                codegen::shadow_css(&self.shadow),
            ),
            Tab::Gradient => (
                codegen::gradient_rust(&self.gradient),
                codegen::gradient_css(&self.gradient),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(self.code_block("rust", "gpui rust code", rust, Lang::Rust, cx))
            .child(self.code_block("css", "nearest css (reference only)", css, Lang::Css, cx))
    }

    fn code_block(
        &self,
        key: &'static str,
        title: &str,
        code: String,
        lang: Lang,
        cx: &mut Context<Self>,
    ) -> Div {
        let copied = self.copied == Some(key);
        let text = code.clone();
        let copy = button(
            format!("copy-{key}"),
            if copied { "copied ✓" } else { "copy" },
        )
        // The browser only allows clipboard writes inside a click handler.
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            this.copied = Some(key);
            cx.notify();
        }));
        let lines = code.lines().map(move |line| {
            // An empty line would collapse to zero height.
            let line = if line.is_empty() {
                " ".to_string()
            } else {
                line.to_string()
            };
            let highlights = highlight(&line, lang);
            div()
                .whitespace_nowrap()
                .child(StyledText::new(line).with_highlights(highlights))
        });
        let narrow = self.narrow;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(SLATE_900))
                            .child(title.to_string()),
                    )
                    .child(copy),
            )
            .child(
                div()
                    .id(format!("code-{key}"))
                    .overflow_x_scroll()
                    .py_4()
                    .px_5()
                    .rounded(px(8.))
                    .bg(rgb(SLATE_800))
                    .text_color(rgb(SLATE_200))
                    .font_family(MONO_FONT)
                    .text_size(px(if narrow { 12. } else { 14. }))
                    .line_height(relative(1.7))
                    .flex()
                    .flex_col()
                    .children(lines),
            )
    }

    fn tab_button(&self, tab: Tab, label: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        chip(label, label, self.tab == tab).on_click(cx.listener(move |this, _, _, cx| {
            this.tab = tab;
            this.editing = None;
            this.copied = None;
            cx.notify();
        }))
    }
}

impl Render for StyleGenerator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Bounds from controls that are no longer shown (removed layer, other tab) must not linger.
        self.drag_bounds.borrow_mut().clear();
        self.narrow = window.viewport_size().width < px(NARROW);
        let narrow = self.narrow;

        let controls = match self.tab {
            Tab::Shadow => self.shadow_controls(cx),
            Tab::Gradient => self.gradient_controls(cx),
        };
        let preview = match self.tab {
            Tab::Shadow => self.shadow_preview(),
            Tab::Gradient => self.gradient_preview(),
        };
        let dark_stage = self.dark_stage;
        let stage_label = if dark_stage { "light bg" } else { "dark bg" };
        let stage_toggle = button("stage", stage_label).on_click(cx.listener(|this, _, _, cx| {
            this.dark_stage = !this.dark_stage;
            cx.notify();
        }));

        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .px_2()
            .child(
                div()
                    .font_family(TITLE_FONT)
                    .text_size(px(if narrow { 20. } else { 24. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(SLATE_900))
                    .child(">_ gpui style generator"),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.tab_button(Tab::Shadow, "Box shadow", cx))
                    .child(self.tab_button(Tab::Gradient, "Gradient", cx)),
            );

        let preview_card = card()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .when(dark_stage, |this| this.bg(rgb(SLATE_900)))
            .when(!dark_stage, |this| this.bg(rgb(SLATE_100)))
            .child(preview)
            .child(div().absolute().top_3().right_3().child(stage_toggle));

        let controls_card = card()
            .id("controls")
            .py_5()
            .px(px(if narrow { 16. } else { 24. }))
            .flex()
            .flex_col()
            .gap_6()
            .child(self.presets(cx))
            .child(controls);

        let output_card = card()
            .id("output")
            .py_5()
            .px(px(if narrow { 16. } else { 24. }))
            .child(self.output(cx));

        // Phones: the preview stays on top while the controls and code scroll under it.
        let body = if narrow {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_3()
                .child(preview_card.h(px(220.)).flex_none())
                .child(
                    div()
                        .id("scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(controls_card)
                        .child(output_card),
                )
        } else {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .gap_4()
                .child(controls_card.w(px(400.)).h_full().overflow_y_scroll())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(preview_card.flex_1().min_h(px(260.)))
                        .child(output_card.h(px(340.)).overflow_y_scroll()),
                )
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(if narrow { 12. } else { 16. }))
            .p(px(if narrow { 12. } else { 16. }))
            .bg(rgb(PAGE_BG))
            .text_color(rgb(SLATE_800))
            .font_family(UI_FONT)
            .text_sm()
            // Clicking anywhere outside the text field finishes typing.
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if this.editing.is_some() && !this.field.read(cx).contains(event.position) {
                    this.stop_editing(cx);
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(drag) = this.dragging {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.drag_to(drag, event.position);
                    } else {
                        this.dragging = None;
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.dragging = None;
                    cx.notify();
                }),
            )
            .child(header)
            .child(body)
    }
}

/// Shows a number without needless decimals: 4, 0.5, -2.25.
fn format_value(value: f32) -> String {
    let rounded = crate::model::round(value, 2);
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    format!("{rounded}")
}

fn card() -> Div {
    div()
        .rounded(px(12.))
        .bg(gpui::white())
        .shadow(card_shadow())
}

fn section(title: &str) -> Div {
    div().flex().flex_col().gap_2().child(
        div()
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(IRIS_600))
            .child(title.to_uppercase()),
    )
}

fn label(text: &'static str) -> Div {
    div()
        .w(px(84.))
        .text_color(rgb(SLATE_600))
        .child(text.to_lowercase())
}

fn note(text: &'static str) -> Div {
    div().text_xs().text_color(rgb(SLATE_500)).child(text)
}

/// Diameter of slider and picker thumbs, the size of an iOS slider knob.
const THUMB: f32 = 24.0;

/// The iOS slider knob: a white circle with a soft shadow.
fn thumb() -> Div {
    div()
        .absolute()
        .ml(px(-THUMB / 2.0))
        .size(px(THUMB))
        .rounded_full()
        .bg(gpui::white())
        .shadow(ios_thumb_shadow())
}

/// The iOS color-picker knob: a white ring filled with the color it points at.
fn color_thumb(color: Color) -> Div {
    thumb()
        .border_3()
        .border_color(gpui::white())
        .bg(color.to_hsla())
}

/// An action button: filled with the site's light slate so it reads as a button, darker on hover.
fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    toggle(id, label, false)
}

/// A button that stays dark (the site's active-link look) while it is switched on.
fn toggle(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let button = div()
        .id(id)
        .px_3()
        .py_1p5()
        .rounded(px(6.))
        .font_weight(BUTTON_WEIGHT)
        .cursor_pointer()
        .child(label.into().to_lowercase());
    if on {
        button
            .bg(rgb(SLATE_800))
            .text_color(gpui::white())
            .shadow(nav_active_shadow())
    } else {
        button
            .bg(rgb(SLATE_100))
            .text_color(rgb(SLATE_600))
            .hover(|style| style.bg(rgb(SLATE_200)).text_color(rgb(SLATE_900)))
    }
}

/// A navigation link that can be the current one (dark, like the site's active top link).
fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    let link = div()
        .id(id)
        .px_3()
        .py_1p5()
        .rounded(px(6.))
        .font_weight(BUTTON_WEIGHT)
        .cursor_pointer()
        .child(label.into().to_lowercase());
    if selected {
        link.bg(rgb(SLATE_800))
            .text_color(gpui::white())
            .shadow(nav_active_shadow())
    } else {
        link.text_color(rgb(SLATE_600))
            .hover(|style| style.bg(rgb(SLATE_200)).text_color(rgb(SLATE_900)))
    }
}

/// Preset buttons: filled light slate, darker on hover; the chosen one is the active link.
fn preset_tile(id: String, name: &'static str, selected: bool, swatch: Div) -> Stateful<Div> {
    let tile = div()
        .id(ElementId::Name(id.into()))
        .flex()
        .items_center()
        .gap_2()
        .pl_2()
        .pr_3()
        .py_2()
        .rounded(px(6.))
        .font_weight(BUTTON_WEIGHT)
        .cursor_pointer()
        .child(swatch)
        .child(name.to_lowercase());
    if selected {
        tile.bg(rgb(SLATE_800))
            .text_color(gpui::white())
            .shadow(nav_active_shadow())
    } else {
        tile.bg(rgb(SLATE_100))
            .text_color(rgb(SLATE_600))
            .hover(|style| style.bg(rgb(SLATE_200)).text_color(rgb(SLATE_900)))
    }
}

/// Grey text on light cards, slightly see-through white on dark ones, so the label stays quiet.
fn card_text_color(background: Color) -> Hsla {
    if background.lightness > 60.0 || background.alpha < 40.0 {
        rgb(SLATE_500).into()
    } else {
        hsla(0., 0., 1., 0.8)
    }
}

/// Shows what each end of a color slider looks like.
fn channel_gradient(color: Color, channel: Channel) -> Background {
    let solid = Color {
        alpha: 100.0,
        ..color
    };
    let (from, to) = match channel {
        Channel::Saturation => (
            Color {
                saturation: 0.0,
                ..solid
            },
            Color {
                saturation: 100.0,
                ..solid
            },
        ),
        Channel::Lightness => (
            Color {
                lightness: 0.0,
                ..solid
            },
            Color {
                lightness: 100.0,
                ..solid
            },
        ),
        Channel::Alpha | Channel::Hue => (
            Color {
                alpha: 0.0,
                ..color
            },
            solid,
        ),
    };
    linear_gradient(
        90.,
        linear_color_stop(from.to_hsla(), 0.),
        linear_color_stop(to.to_hsla(), 1.),
    )
}

/// A rainbow needs more than two stops, so it is six gradient pieces side by side.
fn hue_rainbow() -> Div {
    let mut row = div()
        .h(px(THUMB))
        .flex()
        .rounded_full()
        .overflow_hidden()
        .shadow(hairline());
    for piece in 0..6 {
        let from = Color::new(piece as f32 * 60.0, 100.0, 50.0, 100.0);
        let to = Color::new((piece + 1) as f32 * 60.0, 100.0, 50.0, 100.0);
        row = row.child(div().flex_1().h_full().bg(linear_gradient(
            90.,
            linear_color_stop(from.to_hsla(), 0.),
            linear_color_stop(to.to_hsla(), 1.),
        )));
    }
    row
}
