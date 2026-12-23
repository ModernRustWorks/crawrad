//! The Explorer's name dialog: New File, New Folder and Rename ask before the disk.
//! What it says and does is `crawrad_project::name_prompt`; this file draws and answers.

use super::*;
use crawrad_project::form_file::is_form;
use crawrad_project::name_prompt::{Answer, NameAsk, NamePrompt};

impl IdeApp {
    pub(super) fn ask_name(&mut self, cx: &mut Cx, ask: NameAsk) {
        self.name_prompt = Some(NamePrompt::new(ask));
        self.draw_name_prompt(cx);
    }

    fn draw_name_prompt(&mut self, cx: &mut Cx) {
        let open = self.name_prompt.is_some();
        self.ui.widget(id!(name_dialog)).set_visible(cx, open);
        let dlg = self.ui.view(id!(name_dialog.dlg));
        if let Some(p) = &self.name_prompt {
            let ids = [
                id!(rename_title),
                id!(rename_what),
                id!(rename_preview),
                id!(rename_ok),
            ];
            for (id, text) in ids.into_iter().zip(p.labels()) {
                dlg.widget(id).set_text(cx, &text);
            }
            dlg.view(id!(rename_field)).set_visible(cx, p.takes_name());
            if p.focus {
                dlg.text_input(id!(rename_input)).set_text(cx, &p.text);
            }
        }
        self.ui.redraw(cx);
    }

    pub(super) fn focus_name_prompt(&mut self, cx: &mut Cx) {
        let input = (self.ui.view(id!(name_dialog.dlg))).text_input(id!(rename_input));
        if let Some(p) = self.name_prompt.as_mut().filter(|p| p.focus) {
            p.focus = !take_focus(cx, &input, true);
        }
    }

    pub(super) fn answer_name_prompt(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(p) = self.name_prompt.as_mut() else {
            return;
        };
        let dlg = self.ui.view(id!(name_dialog.dlg));
        let input = dlg.text_input(id!(rename_input));
        let cancel = input.escaped(actions) || dlg.button(id!(rename_cancel)).clicked(actions);
        let submit =
            input.returned(actions).is_some() || dlg.button(id!(rename_ok)).clicked(actions);
        match p.answer(input.changed(actions), cancel, submit) {
            Answer::Open if !submit => return,
            Answer::Open => {}
            Answer::Closed => self.name_prompt = None,
            Answer::Done(made, status) => {
                let gone = p.left_behind();
                (self.status, self.name_prompt) = (Some(status), None);
                self.close_gone(cx, &gone);
                if !gone.is_empty() && made.is_file() && is_form(&made) {
                    // Saving generates, and generating carries the code along.
                    let _ = self.abrir_formulario(cx, &made) && self.save_form(cx);
                } else if made.is_file() {
                    self.abrir_no_editor(cx, made);
                }
                self.redraw_panel_list(cx, Panel::Explorer, id!(explorer_body.explorer_list));
            }
        }
        self.draw_name_prompt(cx);
    }
}

/// Gives the field the keyboard, selecting its text; false while it is not drawn yet.
pub(super) fn take_focus(cx: &mut Cx, input: &TextInputRef, select: bool) -> bool {
    if !input.area().is_valid(cx) {
        cx.new_next_frame();
        return false;
    }
    cx.set_key_focus(input.area());
    if let Some(mut field) = input.borrow_mut().filter(|_| select) {
        field.select_all(cx);
    }
    true
}
