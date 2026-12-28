//! The strip of the open forms and files above the editor, and the list of those that do
//! not fit in it.

use super::*;
use crawrad_host::{StripClick, StripRow};
use makepad_code_editor::tab_strip::unseen;

impl IdeApp {
    /// The rows of the strip. What it holds is a host fact (`HostModel::strip`): the shell
    /// only hands over the loose files it owns.
    pub(super) fn open_tabs(&self) -> Vec<StripRow> {
        let foreign = crawrad_host::navigation::foreign_roots();
        let generated = crawrad_codegen::SUFIXO_GERADO;
        let labels = self.abas.labels();
        let file = |(label, file): (&crawrad_host::editor_tabs::Label, &PathBuf)| {
            let mark = crawrad_host::navigation::tab_icon(file, &foreign, generated);
            let deleted = if file.exists() { "" } else { "  deleted" };
            // Unsaved work shows where the X is, as a modern editor does.
            let dirty = self.host.buffer(file).is_some();
            (format!("{mark}{}{deleted}", label.one_line()), dirty)
        };
        let files: Vec<_> = labels.iter().zip(self.abas.files()).map(file).collect();
        self.host.strip(&files)
    }

    pub(super) fn tab_list(&self) -> PortalListRef {
        self.painel(Panel::Design)
            .portal_list(id!(editor_tabs_bar.editor_tabs))
    }

    /// The button `name` at the end of the strip.
    pub(super) fn tabs_button(&self, name: &[LiveId]) -> ButtonRef {
        let bar = self.painel(Panel::Design);
        let actions = bar.widget(id!(editor_tabs_bar.editor_tabs_actions));
        actions.widget(name).button(id!(button))
    }

    /// Brings the tab at `place` of the strip to the front. A form ends in Design, a file in
    /// Code: each takes the centre its own kind belongs to.
    pub(super) fn show_tab(&mut self, cx: &mut Cx, place: usize) {
        match self.host.strip_target(place) {
            StripClick::Form(i) => {
                self.confirmar_edicao(cx);
                self.confirm_event(cx);
                if self.host.bring_to_front(i) {
                    self.front_form_changed(cx);
                }
            }
            StripClick::File(i) if i < self.abas.len() => {
                self.switch_tab(cx, |a| a.activate(i));
                self.show_center(cx, self.centro_das_abas());
            }
            StripClick::File(_) => self.status = Some(format!("There is no tab {place}")),
        }
    }

    /// The menu of the tabs that do not fit in the strip.
    pub(super) fn unseen_tab_rows(&self, cx: &Cx) -> Vec<menu::Row> {
        let (tabs, front) = (
            self.open_tabs(),
            self.host.strip_front(self.abas.active_index()),
        );
        let unseen = unseen(cx, &self.tab_list(), tabs.len()).into_iter();
        let one = |i: usize| (i, tabs[i].label.clone(), front == Some(i), tabs[i].dirty);
        crawrad_actions::menu::unseen_tab_rows(&unseen.map(one).collect::<Vec<_>>())
    }

    /// Once the strip was drawn: the tab that came to the front comes into sight, and the
    /// arrow and the bar are there only while some tab is not.
    pub(super) fn follow_tabs(&mut self, cx: &mut Cx, front: Option<usize>, count: usize) {
        let list = self.tab_list();
        self.tab_strip.follow(cx, &list, front, count);
        let hidden = !unseen(cx, &list, count).is_empty();
        let bar = self.painel(Panel::Design);
        let arrow = bar.widget(id!(editor_tabs_bar.editor_tabs_actions.btn_editor_tabs));
        if arrow.visible() != hidden {
            arrow.set_visible(cx, hidden);
            // The list draws its bar for two tabs that fit.
            let bar_size = if hidden { 4.0 } else { 0.0 };
            list.apply_over(cx, live! { scroll_bar: { bar_size: (bar_size) } });
            bar.redraw(cx);
        }
    }
}
