use crawrad_actions::Panel;
use crawrad_host::navigation::Place;
use crawrad_project::notes_panel::index_project_live;
use makepad_code_editor::notes_panel_view::{
    NotesPanelAction, NotesPanelViewRef, NotesPanelViewWidgetRefExt,
};
use makepad_widgets::*;

use crawrad_runtime_makepad::segment_list::drawn_rects;

use super::{IdeApp, layout};

impl IdeApp {
    pub(super) fn refresh_notes(&mut self, cx: &mut Cx) {
        let root = self.raiz().map(|_| self.raiz_do_projeto());
        let notes = index_project_live(root.as_deref(), |p| self.get_editor_buffer(p));
        self.notes.set_notes(notes);
        self.paint_notes(cx);
    }

    pub(super) fn notes_view(&self) -> NotesPanelViewRef {
        let tab = self.dock().item(layout::tab_of(Panel::Notes));
        tab.notes_panel_view(id!(notes_view))
    }

    pub(super) fn paint_notes(&mut self, cx: &mut Cx) {
        let (head, rows) = (self.notes.view_head(), self.notes.view_rows());
        self.notes_view().set_view(cx, head, rows);
    }

    pub(super) fn notes_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        match self.notes_view().action(actions) {
            NotesPanelAction::None => return,
            NotesPanelAction::Chip(i) => self.notes.pick_chip(i),
            NotesPanelAction::File(choice) => self.notes.pick_file(choice),
            NotesPanelAction::Alert => self.notes.toggle_alert(),
            NotesPanelAction::Group(i) => self.notes.toggle_row(i),
            NotesPanelAction::Open(i) => return self.open_note_row(cx, i, false),
            NotesPanelAction::OpenDialog(i) => return self.open_note_row(cx, i, true),
        }
        self.paint_notes(cx);
    }

    fn open_note_row(&mut self, cx: &mut Cx, row: usize, dialog: bool) {
        let Some((file, line)) = self.notes.note_place(row) else {
            return;
        };
        let file = self.raiz_do_projeto().join(file);
        self.go_to_place(
            cx,
            Place {
                file: file.clone(),
                line,
                byte: 0,
            },
        );
        if dialog {
            self.open_note_dialog_at(cx, &file, line);
        }
    }

    pub(crate) fn measured_notes_rects(&self, cx: &Cx) -> Vec<(usize, [f64; 4])> {
        let view = self.notes_view();
        drawn_rects(
            cx,
            &view.portal_list(),
            view.rows_count(),
            &self.notes_rects,
        )
    }

    pub(super) fn notes_json(&self, cx: &Cx) -> serde_json::Value {
        let rects = self.measured_notes_rects(cx);
        serde_json::from_str(&self.notes_view().rows_json_with_rects(&rects)).unwrap_or_default()
    }
}
