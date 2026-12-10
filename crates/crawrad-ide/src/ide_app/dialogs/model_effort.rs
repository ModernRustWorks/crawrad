//! The Model and Effort dialog. Both lists come from the agent in use.
use super::super::*;
use crawrad_agent::chat_config as menus;
use crawrad_note::note;
use crawrad_runtime_makepad::drive;

/// The two menus this dialog shows, in the order it shows them, each with the
/// drop-down that carries it.
const MENUS: [(&str, &[LiveId]); 2] = [("model", id!(me_model)), ("thought_level", id!(me_effort))];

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
        let dlg = self.ui.widget(id!(model_effort_dialog.dlg));
        let agents = self.agents_on_shelf();
        let shelf = crawrad_agent::acp_shelf::offered(&agents, &self.acp_config);
        let at = shelf.iter().position(|(_, chosen)| *chosen);
        let names: Vec<String> = shelf.iter().map(|(n, _)| n.clone()).collect();
        drive::fill_drop(cx, &dlg, id!(me_agent), names, at);
        let who = crawrad_agent::acp_shelf::chosen_name(&agents, &self.acp_config);
        dlg.label(id!(me_model_label))
            .set_text(cx, &format!("Model ({who})"));
        for (category, drop) in MENUS {
            let (labels, at) = self.menu_choice(category);
            // Through `drive`, so an agent reading the dialog sees the item
            // text and not an empty string beside a combo that plainly
            // reads "Auto" on screen (measured live, 10/12/2026).
            drive::fill_drop(cx, &dlg, drop, labels.clone(), at);
            if category == "thought_level" {
                dlg.view(id!(me_effort_box))
                    .set_visible(cx, !labels.is_empty());
            }
        }
    }

    /// **Points the chat at another agent**, and hands the new one the MCP
    /// servers the old one had.
    ///
    /// The IDE gives its own MCP server to the agent when the session is
    /// made, and only then. Change the agent and say nothing, and the new
    /// one comes up with no tools at all -- it would answer, and be blind.
    /// `warm_live_agent` sees the agent in the warm key change, drops the
    /// old client and warms the new one with `ide_mcp_servers()`.
    ///
    /// The owner, on this: *"aquele agente novo não vai receber. Você vai
    /// ter que fazer uma checagem se teve mudança... e fazer com que a IDE
    /// redispare para ele os MCPs que estão conectados."*
    fn choose_agent_here(&mut self, cx: &mut Cx, nth: usize) {
        let agents = self.agents_on_shelf();
        if crawrad_agent::acp_shelf::choose_nth(nth, &agents, &mut self.acp_config) {
            let _ = self.acp_config.save();
            self.warm_live_agent(cx);
            self.sync_model_button(cx);
        }
        self.draw_model_effort(cx);
        self.refresh(cx);
    }

    /// One menu as the dialog needs it: the labels, and which one holds.
    fn menu_choice(&self, category: &str) -> (Vec<String>, Option<usize>) {
        let Some(menu) = menus::menu_or_catalogue(&self.chat.live, &self.acp_config, category)
        else {
            return (Vec::new(), None);
        };
        let at = menu.items.iter().position(|it| it.selected);
        (menu.items.iter().map(|it| it.label.clone()).collect(), at)
    }

    #[note("ide-app-dialogs-model-effort-ideapp-atender-model-effort")]
    pub(in super::super) fn atender_model_effort(&mut self, cx: &mut Cx, actions: &Actions) {
        if !self.model_effort_open {
            return;
        }
        let dlg = self.ui.widget(id!(model_effort_dialog.dlg));
        if let Some(nth) = dlg.drop_down(id!(me_agent)).selected(actions) {
            self.choose_agent_here(cx, nth);
            return;
        }
        if dlg.button(id!(btn_me_ok)).clicked(actions) {
            self.model_effort_open = false;
            self.draw_model_effort(cx);
            self.refresh(cx);
            return;
        }
        for (category, drop) in MENUS {
            let Some(i) = dlg.drop_down(drop).selected(actions) else {
                continue;
            };
            if let Some(menu) =
                menus::menu_or_catalogue(&self.chat.live, &self.acp_config, category)
                && let Err(e) = menus::pick(&mut self.chat.live, &mut self.acp_config, &menu, i)
            {
                self.status = Some(format!("Could not change {}: {e}", menu.title));
            }
            self.sync_model_button(cx);
            self.draw_model_effort(cx);
            self.refresh(cx);
            return;
        }
    }
}
