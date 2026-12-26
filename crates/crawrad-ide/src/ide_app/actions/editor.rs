//! Code editor actions, center tabs, and open file tabs.

use super::super::*;
use crawrad_host::StripClick;
use crawrad_note::note;

impl IdeApp {
    #[note("ide-app-actions-editor-ideapp-handle-editor-actions")]
    pub(in super::super) fn handle_editor_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.bulb_clicked(cx, actions);
        // LSP status in the bottom bar
        if self
            .ui
            .view(id!(bottom_status_bar.cell_lsp))
            .finger_up(actions)
            .is_some()
        {
            self.toggle_menu(cx, Aberto::LspStatus);
        }

        let mut abas_do_centro = WidgetSet::empty();
        for id in [
            id!(center_tabs_bar.tab_design),
            id!(center_tabs_bar.tab_code),
            id!(center_tabs_bar.tab_history),
            id!(center_tabs_bar.tab_sizes),
            id!(center_tabs_bar.tab_translations),
        ] {
            abas_do_centro.push(self.painel(Panel::Design).widget(id));
        }
        let welcome = self.host.center() == crawrad_host::ViewCenter::Welcome;
        let selected = abas_do_centro.as_radio_button_set().selected(cx, actions);
        if let Some(i) = selected.filter(|_| !welcome) {
            if i == 4 {
                self.show_center(cx, Center::Translations);
            } else if i == 3 {
                self.show_center(cx, Center::Sizes);
            } else if i == 2 {
                // lighting the tab (a Timeline click) selects it again: keep the copy
                if self.host.center() != crawrad_host::ViewCenter::History {
                    self.open_history(cx);
                }
            } else if i == 1 && self.host.center() == crawrad_host::ViewCenter::Code {
            } else if i == 1 {
                let (center, flow) = (self.host.center(), self.flow_doc.as_ref());
                match crawrad_host::flow_doc::code_tab_file(center, flow, self.host.active_file()) {
                    Some(unit) => self.abrir_no_editor(cx, unit),
                    None => self.show_center(cx, Center::Code),
                }
            } else {
                self.abas.show_design();
                let flow_only = self.flow_doc.is_some() && self.host.doc().is_none();
                let volta = self.host.center().design_tab(flow_only);
                self.show_center(cx, volta);
            }
        }

        let tabs = self.tab_list();
        if tabs.any_items_with_actions(actions) {
            let (mut show, mut close) = (None, None);
            for (i, item) in tabs.items_with_actions(actions) {
                let x = item.widget(id!(tab_close)).button(id!(button));
                if x.clicked(actions) {
                    close = Some(i);
                } else if item.button(id!(tab_label)).clicked(actions) {
                    show = Some(i);
                }
            }
            // Which of the two the click landed on is a host fact: the shell asks
            // `strip_target`, so the boundary cannot drift from what was drawn.
            match (close.map(|i| self.host.strip_target(i)), show) {
                (Some(StripClick::Form(i)), _) => self.close_form_tab(cx, i),
                (Some(StripClick::File(i)), _) => {
                    self.abas.close(i);
                    self.show_center(cx, self.centro_das_abas());
                }
                (None, Some(i)) => self.show_tab(cx, i),
                (None, None) => {}
            }
        }
        for (button, menu) in [
            (id!(btn_editor_tabs), Aberto::UnseenTabs),
            (id!(btn_editor_more), Aberto::EditorMore),
        ] {
            if self.tabs_button(button).clicked(actions) {
                self.toggle_menu(cx, menu);
            }
        }

        // The other two buttons at the end of the tabs: the chat, and Split
        if self.tabs_button(id!(btn_editor_ai)).clicked(actions) {
            let chat = crawrad_actions::Args::text("panel", "chat");
            self.execute_with(cx, "layout.toggle_panel", chat);
            self.sincronizar(cx);
        } else if self.tabs_button(id!(btn_editor_split)).clicked(actions) {
            self.status = Some("Editor: Split view".into());
            self.sincronizar(cx);
        }

        // AI code diff review bar actions
        let painel_design = self.painel(Panel::Design);
        let steps = [
            (id!(diff_review_bar.btn_diff_prev), false),
            (id!(diff_review_bar.btn_diff_next), true),
        ];
        for (step, forward) in steps {
            if painel_design.button(step).clicked(actions) {
                self.step_diff_review(cx, forward);
            }
        }
        let btn_diff_acc = painel_design.button(id!(diff_review_bar.btn_diff_accept));
        if btn_diff_acc.clicked(actions)
            && let Some(active_file) = self.reviewed_file().or_else(|| self.active_file_path())
        {
            let _ = self.accept_diff_review(cx, &active_file);
        }
        let btn_diff_rej = painel_design.button(id!(diff_review_bar.btn_diff_reject));
        if btn_diff_rej.clicked(actions)
            && let Some(active_file) = self.reviewed_file().or_else(|| self.active_file_path())
        {
            let _ = self.reject_diff_review(cx, &active_file);
        }

        // The bar runs the same handlers as the catalog's three disk actions.
        if painel_design
            .button(id!(disk_change_bar.btn_disk_keep))
            .clicked(actions)
        {
            self.keep_mine(cx);
        } else if painel_design
            .button(id!(disk_change_bar.btn_disk_reload))
            .clicked(actions)
        {
            self.reload_from_disk(cx);
        } else if painel_design
            .button(id!(disk_change_bar.btn_disk_compare))
            .clicked(actions)
        {
            self.compare_with_disk(cx);
        }

        self.sizes_actions(cx, actions);
        self.translations_actions(cx, actions);
    }
}
