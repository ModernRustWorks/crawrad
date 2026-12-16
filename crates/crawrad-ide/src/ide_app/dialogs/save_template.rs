//! "Save project as template" dialog glue.

use super::super::*;
use crawrad_project::installed_templates::default_store;
use crawrad_project::save_template::SaveDialog;
use makepad_code_editor::save_template_view::{SaveTemplateAction, SaveTemplateViewWidgetRefExt};

impl IdeApp {
    pub(in super::super) fn open_save_template(&mut self, cx: &mut Cx) {
        let Some(dir) = self.raiz() else {
            self.status = Some("Open a project first.".into());
            return self.refresh(cx);
        };
        let Some(store) = default_store() else {
            self.status = Some("Could not locate the template store.".into());
            return self.refresh(cx);
        };
        self.save_template = Some(SaveDialog::open(&dir, &store));
        self.refresh(cx);
    }

    pub(in super::super) fn close_save_template(&mut self, cx: &mut Cx) {
        self.save_template = None;
        self.refresh(cx);
    }

    pub(in super::super) fn draw_save_template(&mut self, cx: &mut Cx) {
        self.show_veil(cx, id!(save_template_dialog), self.save_template.is_some());
        if let Some(d) = &self.save_template {
            self.ui
                .save_template_view(id!(save_template_dialog.dlg))
                .set_view(cx, Some(&d.parts().into()));
        }
    }

    pub(in super::super) fn handle_save_template(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(d) = self.save_template.as_mut() else {
            return;
        };
        match self
            .ui
            .save_template_view(id!(save_template_dialog.dlg))
            .action(actions)
        {
            SaveTemplateAction::None => return,
            SaveTemplateAction::Close => return self.close_save_template(cx),
            SaveTemplateAction::SetName(s) => d.set_name(s),
            SaveTemplateAction::SetCategory(s) => d.set_category(s),
            SaveTemplateAction::SetDescription(s) => d.set_description(s),
            SaveTemplateAction::Tick(i, on) => d.set_ticked(i, on),
            SaveTemplateAction::SetPlaceholder(i, s) => d.set_placeholder(i, s),
            SaveTemplateAction::SetPrompt(i, s) => d.set_prompt(i, s),
            SaveTemplateAction::SetExtra(s) => d.set_extra(s),
            SaveTemplateAction::AddValue => _ = d.add_value(),
            SaveTemplateAction::Save => _ = d.save(),
        }
        self.refresh(cx);
    }
}
