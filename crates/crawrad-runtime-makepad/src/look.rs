//! **How a control paints its text and background**: the `Font` size
//! and the `Color`, read at run time.
//!
//! The generator knows, per class, where a control's text and background live
//! (the widget itself, or the label it wraps) — an unknown live field in
//! `apply_over` is logged as an error by makepad 1.0.0
//! (`live_traits.rs::apply_value_unknown`), so nothing is applied blind. A
//! size of 0 means *the theme's own*, and a colour with alpha 0 the parent's: nothing is
//! applied, and an unstyled form looks as it always did.
//!
//! Makepad 1.0.0 has no font loading by name, so the family a `Font` names
//! only tells whether the text is monospaced; that one, the bold and the italic are
//! the faces of [`crate::faces`].
//!
//! # The text colour, per kind of widget
//!
//! Each widget's `draw_text` mixes the colour of its states (hover, focus,
//! pressed, checked), and they are different fields per widget. A colour
//! the user chose is the text's colour in every one of them except
//! *disabled*, which keeps the theme's: a disabled control has to look
//! disabled whatever its font says.

use crawrad_note::note;
use makepad_widgets::*;

#[note("look-font-size")]
pub fn font_size(cx: &mut Cx, widget: &WidgetRef, size: f32) {
    if size > 0.0 {
        let s = size as f64;
        widget.apply_over(cx, live! { draw_text: { text_style: { font_size: (s) } } });
    }
}

#[note("look-font-face")]
pub fn font_face(cx: &mut Cx, widget: &WidgetRef, bold: bool, italic: bool) {
    crate::faces::apply(cx, widget, crate::faces::Face::of(bold, italic));
}

#[note("look-background")]
pub fn background(cx: &mut Cx, widget: &WidgetRef, rgba: [f32; 4], show_bg: bool) {
    if rgba[3] > 0.0 {
        let c = vec4(rgba[0], rgba[1], rgba[2], rgba[3]);
        if show_bg {
            widget.apply_over(cx, live! { show_bg: true, draw_bg: { color: (c) } });
        } else {
            widget.apply_over(cx, live! { draw_bg: { color: (c) } });
        }
    } else if show_bg {
        widget.apply_over(cx, live! { show_bg: false });
    }
}

/// `rgba` with `share` of white mixed in, or of black when it is below zero.
fn tinted([r, g, b, a]: [f32; 4], share: f32) -> [f32; 4] {
    let to = if share < 0.0 { 0.0 } else { 1.0 };
    let mix = |channel: f32| channel + (to - channel) * share.abs();
    [mix(r), mix(g), mix(b), a]
}

/// The outline of a button whose face is `rgba`. A dark face needs a lighter one to
/// be seen on a dark form; a strong colour stands out by itself, and the theme's
/// grey around it looked like dirt.
pub fn button_edge(rgba: [f32; 4]) -> [f32; 4] {
    let [r, g, b, _] = rgba;
    let light = 0.299 * r + 0.587 * g + 0.114 * b;
    if light < 0.25 {
        tinted(rgba, 0.115)
    } else {
        rgba
    }
}

/// Gives a button the face `rgba`: its own colour at rest, a little lighter under
/// the pointer and darker when pressed. Only the colour at rest used to be written,
/// so a red button turned the theme's grey under the pointer. An alpha of 0 keeps
/// the theme's.
pub fn button(cx: &mut Cx, widget: &WidgetRef, rgba: [f32; 4]) {
    if rgba[3] == 0.0 {
        return;
    }
    let [rest, over, down, edge] = [
        rgba,
        tinted(rgba, 0.08),
        tinted(rgba, -0.15),
        button_edge(rgba),
    ]
    .map(|[r, g, b, a]| vec4(r, g, b, a));
    widget.apply_over(
        cx,
        live! { draw_bg: {
            color: (rest), color_hover: (over), color_focus: (rest), color_down: (down),
            border_color_1: (edge), border_color_1_focus: (edge),
            border_color_1_hover: (edge), border_color_1_down: (edge)
        } },
    );
}

/// The browser page: a form with no colour of its own, whose theme
/// is `thSystem`, is a white page when the app runs as WebAssembly — the
/// generator links makepad's light theme there, and this is its background.
pub fn light_page(cx: &mut Cx, ui: &WidgetRef) {
    let white = vec4(1.0, 1.0, 1.0, 1.0);
    ui.apply_over(cx, live! { pass: { clear_color: (white) } });
    // the body is a child of the window, reached by name and not as a field
    ui.widget(id!(body))
        .apply_over(cx, live! { draw_bg: { color: (white) } });
}

#[note("look-textstates")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextStates {
    /// A label: one colour.
    Plain,
    /// A button or a text box: normal, hover, focus and pressed.
    Pressable,
    /// A check box or a radio button: those, and checked.
    Toggle,
}

#[note("look-text-color")]
pub fn text_color(cx: &mut Cx, widget: &WidgetRef, rgba: [u8; 4], states: TextStates) {
    if rgba[3] == 0 {
        return;
    }
    let c = vec4(
        f32::from(rgba[0]) / 255.0,
        f32::from(rgba[1]) / 255.0,
        f32::from(rgba[2]) / 255.0,
        f32::from(rgba[3]) / 255.0,
    );
    match states {
        TextStates::Plain => widget.apply_over(cx, live! { draw_text: { color: (c) } }),
        TextStates::Pressable => widget.apply_over(
            cx,
            live! { draw_text: { color: (c), color_hover: (c), color_focus: (c), color_down: (c) } },
        ),
        TextStates::Toggle => widget.apply_over(
            cx,
            live! { draw_text: { color: (c), color_hover: (c), color_focus: (c), color_down: (c), color_active: (c) } },
        ),
    }
}

#[cfg(test)]
#[path = "test/look/test.rs"]
mod tests;
