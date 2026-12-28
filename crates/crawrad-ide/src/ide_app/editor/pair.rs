//! Two editors side by side. The one in front is the active tab's, and is what
//! `code_view` hands back; `EditorTabs` knows the other's file.

use super::*;
use crawrad_project::source::without_cr;
use makepad_code_editor::editor_pair::{EditorPairRef, EditorPairWidgetRefExt};
use std::path::Path;

impl IdeApp {
    pub(super) fn editor_pair(&self) -> EditorPairRef {
        self.painel(Panel::Design).editor_pair(id!(editor_pair))
    }

    /// The code editor in front.
    pub(in crate::ide_app) fn code_view(&self) -> WidgetRef {
        self.editor_pair().code(self.abas.right_in_front())
    }

    /// `editor.split`, and the button of the editor's bar: two, or back to one.
    pub(super) fn split_editor(&mut self, cx: &mut Cx) {
        let was_right = self.abas.right_in_front();
        self.abas.split();
        if self.abas.beside().is_some() {
            self.editor_pair().split_from(cx, was_right);
        }
        self.show_turned_editor(cx);
    }

    /// `editor.other_editor`, and a click in the editor beside.
    pub(super) fn cross_editors(&mut self, cx: &mut Cx) {
        self.colher_do_editor(cx);
        self.remember_front_caret(cx);
        if self.abas.cross() {
            self.editor_pair().settle(self.abas.right_in_front());
            self.show_turned_editor(cx);
        }
    }

    fn show_turned_editor(&mut self, cx: &mut Cx) {
        self.marks_seen = Default::default();
        self.show_center(cx, Center::Code);
        cx.set_key_focus(self.code_view().area());
        self.sincronizar(cx);
    }

    /// The person clicked in the editor beside: it comes to the front.
    pub(super) fn follow_editor_focus(&mut self, cx: &mut Cx) {
        let other = self.editor_pair().code(!self.abas.right_in_front());
        if self.abas.beside().is_some() && cx.has_key_focus(other.area()) {
            self.cross_editors(cx);
        }
    }

    /// The front editor is about to be given `text`.
    pub(super) fn before_editor_text(&mut self, cx: &mut Cx, text: &str) {
        let (tabs, pair) = (&self.abas, self.editor_pair());
        let same = tabs.beside().is_some() && tabs.beside() == tabs.active_file();
        pair.before_text(cx, tabs.right_in_front(), same, text);
    }

    /// The editor beside shows its file as it is now, typed or on disk.
    pub(super) fn show_beside(&mut self, cx: &mut Cx) {
        let (tabs, pair) = (&self.abas, self.editor_pair());
        let (right, beside) = (tabs.right_in_front(), tabs.beside());
        let name = |f: Option<&Path>| {
            let name = f.and_then(Path::file_name).unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        let names = [name(tabs.active_file()), name(beside)];
        pair.show(cx, right, beside.is_some(), [&names[0], &names[1]]);
        let Some(file) = beside else { return };
        let same = tabs.active_file() == Some(file);
        let text = (!same).then(|| match self.host.buffer(file) {
            Some(typed) => typed.to_owned(),
            None => without_cr(&std::fs::read_to_string(file).unwrap_or_default()),
        });
        pair.follow(cx, right, text.as_deref());
        let generated = file
            .to_string_lossy()
            .ends_with(crawrad_codegen::SUFIXO_GERADO);
        (pair.code(!right)).apply_over(cx, live! { editor: { read_only: (generated) } });
    }
}
