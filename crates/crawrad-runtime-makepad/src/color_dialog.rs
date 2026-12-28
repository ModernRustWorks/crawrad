//! The colour window of a `ColorDialog`, drawn over the form.
//!
//! It lives inside the message window (`crate::dialogs`), which every program
//! already has: the same veil, and the same place in the order of the events.

use crate::{CrawradColorSquareWidgetRefExt, CrawradHueStripWidgetRefExt};
use crawrad_ir::Color;
use crawrad_ir::color_dialog::{Channel, ColorDialog, RECENT_MAX};
use crawrad_runtime::color_dialog as window;
use crawrad_runtime::dialogs::ModalResult;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::shaders::*;
    use link::theme::*;
    use link::widgets::*;

    CrawradColorCell = <RoundedView> {
        width: 22.0, height: 22.0, show_bg: true,
        draw_bg: { color: #000, border_radius: 2.0, border_size: 1.0, border_color: (CRAWRAD_COLOR_DLG_BORDER) }
        // The click has no surface of its own: the cell shows through.
        pick = <Button> {
            width: Fill, height: Fill, margin: 0., padding: 0., text: ""
            draw_bg: { color: #0000, color_hover: #ffffff22, color_down: #ffffff44, color_focus: #0000, border_size: 0.0 }
        }
    }
    CrawradColorRow = <View> { width: Fit, height: Fit, flow: Right, spacing: 4.0 }
    CrawradColorName = <Label> { padding: 0.0, draw_text: { color: (CRAWRAD_COLOR_TEXT_MAIN), text_style: { font_size: 9.0 } } }
    CrawradColorField = <View> { width: Fit, height: Fit, flow: Down, spacing: 4.0 }

    pub CrawradColorBox = <View> {
        visible: false,
        width: 460.0, height: Fit, flow: Down, padding: 14.0, spacing: 10.0,
        show_bg: true,
        draw_bg: {
            color: (CRAWRAD_COLOR_DLG_BG)
            instance border_color: (CRAWRAD_COLOR_DLG_BORDER)
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, 4.0);
                sdf.fill_keep(self.color);
                sdf.stroke(self.border_color, 1.0);
                return sdf.result;
            }
        }
        color_title = <Label> { padding: 0.0, draw_text: { color: (CRAWRAD_COLOR_TEXT_BRIGHT), text_style: { font_size: 13.0 } } }
        <View> {
            width: Fill, height: Fit, flow: Right, spacing: 16.0,
            <View> {
                width: Fit, height: Fit, flow: Down, spacing: 8.0,
                <View> { width: Fit, height: Fit, flow: Right, spacing: 8.0,
                    color_square = <CrawradColorSquare> { width: 170.0, height: 170.0 } color_hue = <CrawradHueStrip> { height: 170.0 } }
                <View> { width: Fit, height: Fit, flow: Right, spacing: 8.0,
                    color_current = <CrawradColorCell> { width: 94.0, height: 24.0 }
                    color_new = <CrawradColorCell> { width: 94.0, height: 24.0 } }
            }
            <View> {
                width: Fill, height: Fit, flow: Down, spacing: 5.0,
                <CrawradColorName> { text: "Basic colours" }
                <CrawradColorRow> { color_basic_0 = <CrawradColorCell> {} color_basic_1 = <CrawradColorCell> {} color_basic_2 = <CrawradColorCell> {} color_basic_3 = <CrawradColorCell> {} color_basic_4 = <CrawradColorCell> {} color_basic_5 = <CrawradColorCell> {} color_basic_6 = <CrawradColorCell> {} color_basic_7 = <CrawradColorCell> {} }
                <CrawradColorRow> { color_basic_8 = <CrawradColorCell> {} color_basic_9 = <CrawradColorCell> {} color_basic_10 = <CrawradColorCell> {} color_basic_11 = <CrawradColorCell> {} color_basic_12 = <CrawradColorCell> {} color_basic_13 = <CrawradColorCell> {} color_basic_14 = <CrawradColorCell> {} color_basic_15 = <CrawradColorCell> {} }
                color_recents = <View> { visible: false, width: Fit, height: Fit, flow: Down, spacing: 5.0,
                    <CrawradColorName> { text: "Recent" }
                    <CrawradColorRow> { color_recent_0 = <CrawradColorCell> {} color_recent_1 = <CrawradColorCell> {} color_recent_2 = <CrawradColorCell> {} color_recent_3 = <CrawradColorCell> {} color_recent_4 = <CrawradColorCell> {} color_recent_5 = <CrawradColorCell> {} color_recent_6 = <CrawradColorCell> {} color_recent_7 = <CrawradColorCell> {} }
                }
                <CrawradColorRow> {
                    <CrawradColorField> { <CrawradColorName> { text: "Hex" } color_hex = <TextInput> { width: 100.0, height: Fit } }
                    <CrawradColorField> { <CrawradColorName> { text: "Alpha" } color_alpha = <TextInput> { width: 55.0, height: Fit } }
                }
                <CrawradColorRow> {
                    <CrawradColorField> { <CrawradColorName> { text: "Red" } color_red = <TextInput> { width: 55.0, height: Fit } }
                    <CrawradColorField> { <CrawradColorName> { text: "Green" } color_green = <TextInput> { width: 55.0, height: Fit } }
                    <CrawradColorField> { <CrawradColorName> { text: "Blue" } color_blue = <TextInput> { width: 55.0, height: Fit } }
                }
                color_error = <CrawradColorName> { width: Fill, height: Fit, draw_text: { color: #ff7b72 }, text: "" }
            }
        }
        <View> {
            width: Fill, height: 26.0, flow: Right, align: { x: 1.0, y: 0.5 }, spacing: 8.0,
            color_cancel = <Button> { width: 80.0, height: 26.0, text: "Cancel" }
            color_ok = <Button> { width: 80.0, height: 26.0, draw_bg: { color: #de5a2b }, text: "OK" }
        }
    }
}

const FIELDS: [(&[LiveId], Option<Channel>); 5] = [
    (id!(color_hex), None),
    (id!(color_red), Some(Channel::Red)),
    (id!(color_green), Some(Channel::Green)),
    (id!(color_blue), Some(Channel::Blue)),
    (id!(color_alpha), Some(Channel::Alpha)),
];

/// The cells one can click: the basic colours, then the recent ones.
fn cells(recent: &[Color]) -> impl Iterator<Item = (LiveId, Option<Color>)> + '_ {
    let basic = ColorDialog::basic().into_iter().enumerate();
    let basic = basic.map(|(i, (_, c))| (format!("color_basic_{i}"), Some(c)));
    let recent = (0..RECENT_MAX).map(|i| (format!("color_recent_{i}"), recent.get(i).copied()));
    basic
        .chain(recent)
        .map(|(name, c)| (LiveId::from_str(&name), c))
}

fn paint(cx: &mut Cx, cell: &ViewRef, c: Color) {
    let c = vec4(c.r as f32, c.g as f32, c.b as f32, c.a as f32) / 255.0;
    cell.apply_over(cx, live! { draw_bg: { color: (c) } });
    cell.redraw(cx);
}

/// Whether a `ColorDialog` is open.
pub fn is_open() -> bool {
    window::with_open(|_| ()).is_some()
}

/// Shows the open window in `view`, a `CrawradColorBox`, or hides it. The text
/// of the fields is written when it opens and when the colour changes, never
/// over what the person is typing.
pub fn sync(cx: &mut Cx, view: &ViewRef) {
    let was_shown = view.visible();
    view.set_visible(cx, is_open());
    window::with_open(|model| {
        if !was_shown {
            view.label(id!(color_error)).set_text(cx, "");
            write_fields(cx, view, model);
        }
        view.label(id!(color_title)).set_text(cx, &model.title);
        let (s, v) = model.saturation_value();
        view.crawrad_color_square(id!(color_square))
            .set(cx, model.hue(), s, v);
        view.crawrad_hue_strip(id!(color_hue))
            .set(cx, model.hue() / 360.0);
        paint(cx, &view.view(id!(color_current)), model.current);
        paint(cx, &view.view(id!(color_new)), model.chosen);
        view.view(id!(color_recents))
            .set_visible(cx, !model.recent.is_empty());
        for (name, c) in cells(&model.recent) {
            let cell = view.view(&[name]);
            cell.set_visible(cx, c.is_some());
            if let Some(c) = c {
                paint(cx, &cell, c);
            }
        }
    });
}

fn write_fields(cx: &mut Cx, view: &ViewRef, model: &ColorDialog) {
    let f = model.fields();
    for ((path, _), text) in FIELDS.iter().zip([f.hex, f.red, f.green, f.blue, f.alpha]) {
        view.text_input(path).set_text(cx, &text);
    }
}

/// What the person did in the window; `true` when it changed or closed.
pub fn handle_actions(cx: &mut Cx, view: &ViewRef, actions: &Actions) -> bool {
    let Some((moved, said)) = window::with_open(|model| {
        let (before, mut said) = (model.chosen, None);
        if let Some((s, v)) = view.crawrad_color_square(id!(color_square)).picked(actions) {
            model.pick_square(s, v);
        } else if let Some(f) = view.crawrad_hue_strip(id!(color_hue)).picked(actions) {
            model.pick_hue(f);
        }
        let clicked = cells(&model.recent)
            .find(|(name, _)| view.view(&[*name]).button(id!(pick)).clicked(actions));
        if let Some((_, Some(c))) = clicked {
            model.pick(c);
        }
        for (path, channel) in FIELDS {
            if let Some((text, _)) = view.text_input(path).returned(actions) {
                let set = match channel {
                    None => model.set_hex(&text),
                    Some(ch) => model.set_channel(ch, &text),
                };
                said = Some(set.err().unwrap_or_default());
            }
        }
        let moved = model.chosen != before;
        if moved || said.is_some() {
            write_fields(cx, view, model);
        }
        (moved, said)
    }) else {
        return false;
    };
    if let Some(said) = &said {
        view.label(id!(color_error)).set_text(cx, said);
    }
    let closed = if view.button(id!(color_ok)).clicked(actions) {
        window::close(ModalResult::Ok)
    } else if view.button(id!(color_cancel)).clicked(actions) {
        window::close(ModalResult::Cancel)
    } else {
        false
    };
    let changed = moved || said.is_some() || closed;
    if changed {
        sync(cx, view);
    }
    changed
}

/// Closes the open window on Escape; `true` when it closed.
pub fn handle_event(cx: &mut Cx, view: &ViewRef, event: &Event) -> bool {
    let escape = matches!(event, Event::KeyDown(key) if key.key_code == KeyCode::Escape);
    let closed = escape && window::close(ModalResult::Cancel);
    if closed {
        sync(cx, view);
    }
    closed
}
