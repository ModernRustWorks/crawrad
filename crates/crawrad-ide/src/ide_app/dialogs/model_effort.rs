//! The Model and Effort dialog. The three lists come from the agent in use.
use super::super::*;
use crawrad_agent::acp_choices as choices;
use crawrad_note::note;
use makepad_code_editor::model_effort_view::{ModelEffortAction, ModelEffortViewWidgetRefExt};

/// The agent's own menus, in the order the body shows them, after the shelf.
const MENUS: [&str; 2] = ["model", "thought_level"];

impl IdeApp {
    #[note("ide-app-dialogs-model-effort-ideapp-open-model-effort")]
    pub(in super::super) fn open_model_effort(&mut self, cx: &mut Cx) {
        self.model_effort_open = true;
        self.draw_model_effort(cx);
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-model-effort-ideapp-draw-model-effort")]
    pub(in super::super) fn draw_model_effort(&mut self, cx: &mut Cx) {
        self.show_veil(cx, id!(model_effort_dialog), self.model_effort_open);
        if !self.model_effort_open {
            return;
        }
        let agents = self.agents_on_shelf();
        let who = crawrad_agent::acp_shelf::chosen_name(&agents, &self.acp_config);
        let offers = [
            choices::agents_offered(&agents, &self.acp_config),
            choices::menu_offered(&self.chat.live, &self.acp_config, MENUS[0]),
            choices::menu_offered(&self.chat.live, &self.acp_config, MENUS[1]),
        ];
        self.ui
            .model_effort_view(id!(model_effort_dialog.dlg.me_body))
            .set_offers(cx, &who, offers.map(|o| (o.labels, o.at)));
    }

    /// **Carries a choice into what it changes**, whoever made it: a
    /// reader through the body's action, an agent through `set_field`.
    #[note("ide-app-dialogs-model-effort-ideapp-apply-combo-choice")]
    pub(in super::super) fn apply_combo_choice(&mut self, cx: &mut Cx, list: usize, at: usize) {
        if list == 0 {
            self.point_chat_at_agent(cx, at);
        } else {
            let menu = MENUS[list - 1];
            let took = choices::take_in_menu(&mut self.chat.live, &mut self.acp_config, menu, at);
            if let Err(e) = took {
                self.status = Some(e);
            }
            self.sync_model_button(cx);
        }
        self.draw_model_effort(cx);
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-model-effort-ideapp-atender-model-effort")]
    pub(in super::super) fn atender_model_effort(&mut self, cx: &mut Cx, actions: &Actions) {
        if !self.model_effort_open {
            return;
        }
        if self
            .ui
            .widget(id!(model_effort_dialog.dlg))
            .button(id!(btn_me_ok))
            .clicked(actions)
        {
            self.model_effort_open = false;
            self.draw_model_effort(cx);
            self.refresh(cx);
            return;
        }
        let body = self
            .ui
            .model_effort_view(id!(model_effort_dialog.dlg.me_body));
        if let ModelEffortAction::Took { list, at } = body.action(cx, actions) {
            self.apply_combo_choice(cx, list, at);
        }
    }
}
