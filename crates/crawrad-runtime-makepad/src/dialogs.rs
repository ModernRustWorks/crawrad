//! Native modal message dialog implementation for Makepad projects.
//!
//! Provides Makepad DSL and synchronization logic for native dark message dialogs
//! with SDF rounded boxes, Rust Orange buttons, and Enter/Esc keyboard cycle.

use crate::color_dialog;
use crawrad_note::note;
use crawrad_runtime::dialogs::{
    DialogButtons, ModalResult, active_dialog, is_dialog_open, resolve_dialog,
};
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::theme::*;
    use link::shaders::*;

    pub CrawradMessageDialog = <View> {
        visible: false,
        width: Fill, height: Fill,
        flow: Overlay,
        align: { x: 0.5, y: 0.5 },
        show_bg: true,
        draw_bg: { color: vec4(0.0, 0.0, 0.0, 0.6) }

        color_box = <CrawradColorBox> {}

        dlg_box = <View> {
            width: 440.0, height: Fit,
            flow: Down,
            padding: 20.0,
            spacing: 16.0,
            show_bg: true,
            draw_bg: {
                color: (CRAWRAD_COLOR_DLG_BG)
                instance border_color: (CRAWRAD_COLOR_DLG_BORDER)
                instance radius: 4.0
                fn pixel(self) -> vec4 {
                    let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                    sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, self.radius);
                    sdf.fill_keep(self.color);
                    sdf.stroke(self.border_color, 1.0);
                    return sdf.result;
                }
            }

            dlg_header = <View> {
                width: Fill, height: Fit,
                flow: Right,
                align: { y: 0.5 },
                spacing: 10.0,

                dlg_icon = <Label> {
                    width: Fit, height: Fit,
                    draw_text: {
                        color: #de5a2b,
                        text_style: { font_size: 18.0 }
                    }
                    text: "ℹ"
                }
                dlg_title = <Label> {
                    width: Fill, height: Fit,
                    draw_text: {
                        color: (CRAWRAD_COLOR_TEXT_BRIGHT),
                        text_style: { font_size: 13.0 }
                    }
                    text: "Information"
                }
            }

            dlg_body = <Label> {
                width: Fill, height: Fit,
                draw_text: {
                    color: (CRAWRAD_COLOR_TEXT_MAIN),
                    text_style: { font_size: 11.0 }
                }
                text: ""
            }

            dlg_footer = <View> {
                width: Fill, height: 32.0,
                flow: Right,
                align: { x: 1.0, y: 0.5 },
                spacing: 8.0,

                dlg_btn_cancel = <Button> {
                    visible: false,
                    width: 80.0, height: 26.0,
                    draw_bg: {
                        instance radius: 2.0
                    }
                    text: "Cancel"
                }
                dlg_btn_no = <Button> {
                    visible: false,
                    width: 75.0, height: 26.0,
                    draw_bg: {
                        instance radius: 2.0
                    }
                    text: "No"
                }
                dlg_btn_yes = <Button> {
                    visible: false,
                    width: 75.0, height: 26.0,
                    draw_bg: {
                        color: #de5a2b
                        instance radius: 2.0
                    }
                    text: "Yes"
                }
                dlg_btn_ok = <Button> {
                    visible: true,
                    width: 80.0, height: 26.0,
                    draw_bg: {
                        color: #de5a2b
                        instance radius: 2.0
                    }
                    text: "OK"
                }
            }
        }
    }
}

#[note("dialogs-sync-message-dialog")]
pub fn sync_message_dialog(cx: &mut Cx, view: &WidgetRef) {
    let open = is_dialog_open();
    // A message is answered before the colour under it.
    view.set_visible(cx, open || color_dialog::is_open());
    view.view(id!(dlg_box)).set_visible(cx, open);
    color_dialog::sync(cx, &view.view(id!(color_box)));
    if !open {
        return;
    }

    if let Some(req) = active_dialog() {
        view.label(id!(dlg_title)).set_text(cx, &req.title);
        view.label(id!(dlg_body)).set_text(cx, &req.message);
        view.label(id!(dlg_icon))
            .set_text(cx, req.kind.icon_symbol());

        // Set icon color
        let (r, g, b) = req.kind.icon_color_rgb();
        let color = vec4(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0);
        view.label(id!(dlg_icon))
            .apply_over(cx, live! { draw_text: { color: (color) } });

        // Update button visibilities
        let show_ok = req.buttons == DialogButtons::Ok || req.buttons == DialogButtons::OkCancel;
        let show_cancel =
            req.buttons == DialogButtons::OkCancel || req.buttons == DialogButtons::YesNoCancel;
        let show_yes =
            req.buttons == DialogButtons::YesNo || req.buttons == DialogButtons::YesNoCancel;
        let show_no =
            req.buttons == DialogButtons::YesNo || req.buttons == DialogButtons::YesNoCancel;

        view.button(id!(dlg_btn_ok)).set_visible(cx, show_ok);
        view.button(id!(dlg_btn_cancel))
            .set_visible(cx, show_cancel);
        view.button(id!(dlg_btn_yes)).set_visible(cx, show_yes);
        view.button(id!(dlg_btn_no)).set_visible(cx, show_no);
    }
}

#[note("dialogs-handle-dialog-actions")]
pub fn handle_dialog_actions(cx: &mut Cx, view: &WidgetRef, actions: &Actions) -> bool {
    if !is_dialog_open() {
        let closed_or_changed =
            color_dialog::handle_actions(cx, &view.view(id!(color_box)), actions);
        if closed_or_changed {
            sync_message_dialog(cx, view);
        }
        return closed_or_changed;
    }

    if view.button(id!(dlg_btn_ok)).clicked(actions) {
        resolve_dialog(ModalResult::Ok);
        sync_message_dialog(cx, view);
        return true;
    }
    if view.button(id!(dlg_btn_yes)).clicked(actions) {
        resolve_dialog(ModalResult::Yes);
        sync_message_dialog(cx, view);
        return true;
    }
    if view.button(id!(dlg_btn_no)).clicked(actions) {
        resolve_dialog(ModalResult::No);
        sync_message_dialog(cx, view);
        return true;
    }
    if view.button(id!(dlg_btn_cancel)).clicked(actions) {
        resolve_dialog(ModalResult::Cancel);
        sync_message_dialog(cx, view);
        return true;
    }

    false
}

#[note("dialogs-handle-dialog-key")]
pub fn handle_dialog_key(cx: &mut Cx, view: &WidgetRef, event: &Event) -> bool {
    crate::events::watch_buttons(event);
    if !is_dialog_open() {
        if color_dialog::handle_event(cx, &view.view(id!(color_box)), event) {
            sync_message_dialog(cx, view);
            return true;
        }
        if !color_dialog::is_open() {
            return false;
        }
    } else if let Event::KeyDown(ke) = event
        && let Some(req) = active_dialog()
    {
        let answer = match ke.key_code {
            KeyCode::ReturnKey => Some(req.buttons.default_result()),
            KeyCode::Escape => Some(req.buttons.cancel_result()),
            _ => None,
        };
        if let Some(answer) = answer {
            resolve_dialog(answer);
            sync_message_dialog(cx, view);
            return true;
        }
    }
    if !held(event) {
        return false;
    }
    let actions = cx.capture_actions(|cx| view.handle_event(cx, event, &mut Scope::empty()));
    handle_dialog_actions(cx, view, &actions);
    true
}

/// Whether an open box keeps `event` from the form behind it: all that the person
/// does. That the form lost the keyboard to the box, the form has to know.
fn held(event: &Event) -> bool {
    !matches!(event, Event::KeyFocus(_) | Event::KeyFocusLost(_))
        && crate::screens::is_input_event(event)
}

#[cfg(test)]
#[path = "test/dialogs/test.rs"]
mod tests;
