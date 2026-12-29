//! What the screen of projects shows and does.

use crate::form_main::{sheet, store};
use crate::form_projects_designer::{Color, FormProjects, ModalResult};

/// The colours offered to new projects, one after the other.
const COLOURS: [&str; 6] = [
    "#0F766E", "#B45309", "#4F46E5", "#BE185D", "#15803D", "#0369A1",
];

impl FormProjects {
    pub(super) fn start(&mut self) {
        self.conn1.url = store::url();
    }

    pub(super) fn start_project(&mut self) {
        let next = self.ds_projects.rows().len() % COLOURS.len();
        let filled = [
            self.ds_projects.projects_color.set_text(COLOURS[next]),
            self.ds_projects.projects_planned.set_text("0"),
        ];
        let refused = filled.into_iter().find_map(Result::err);
        self.lbl_error.text = refused.unwrap_or_default();
    }

    /// The square beside the button has the colour of the project.
    pub(super) fn show_colour(&mut self) {
        if let Some([r, g, b]) = sheet::colour(&self.ds_projects.projects_color.text()) {
            self.pnl_color.color = Color { r, g, b, a: 255 };
        }
    }

    pub(super) fn ask_colour(&mut self) {
        self.dlg_color.color = self.pnl_color.color;
        self.dlg_color.execute();
    }

    pub(super) fn keep_colour(&mut self) {
        if self.dlg_color.modal_result != ModalResult::Ok {
            return;
        }
        let Color { r, g, b, .. } = self.dlg_color.color;
        let chosen = format!("#{r:02X}{g:02X}{b:02X}");
        if let Err(why) = self.ds_projects.projects_color.set_text(&chosen) {
            self.lbl_error.text = why;
        }
        self.show_colour();
    }

    pub(super) fn ask(&mut self) {
        if self.ds_projects.rows().is_empty() {
            return;
        }
        let name = self.ds_projects.projects_name.text();
        self.dlg_delete.text = format!("Delete \"{name}\"? Its entries stay in the sheet.");
        self.dlg_delete.execute();
    }

    pub(super) fn answered(&mut self) {
        if self.dlg_delete.modal_result == ModalResult::Yes {
            self.ds_projects.delete();
        }
    }

    pub(super) fn tell(&mut self, message: &str) {
        self.lbl_error.text = if message.contains("UNIQUE") {
            "There is a project with this name already.".to_string()
        } else if self.ds_projects.projects_name.text().trim().is_empty() {
            "The project needs a name.".to_string()
        } else if message.contains("planned") {
            "The planned hours are a number, such as 20.".to_string()
        } else {
            message.to_string()
        };
    }
}
