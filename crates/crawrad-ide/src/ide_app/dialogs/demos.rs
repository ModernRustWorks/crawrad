//! The Demos screen (#610): draws and answers.
//! What it says and does is `crawrad_project::demos_screen`.

use super::super::*;
use super::exit::AfterSaving;
use crawrad_project::demos_screen::{DemosScreen, Step};
use crawrad_project::workspace;
use makepad_code_editor::demos_view::{DemosAction, DemosViewWidgetRefExt};

impl IdeApp {
    pub(in super::super) fn open_demos(&mut self, cx: &mut Cx) {
        let first = self.welcome.first().map(PathBuf::as_path);
        let projects = workspace::initial_project_parent(first).unwrap_or_default();
        match DemosScreen::open(env!("CARGO_PKG_VERSION"), &projects) {
            Ok(screen) => self.demos = Some(screen),
            Err(why) => self.status = Some(why),
        }
        self.refresh(cx);
    }

    pub(in super::super) fn draw_demos(&mut self, cx: &mut Cx) {
        self.show_veil(cx, id!(demos_dialog), self.demos.is_some());
        if let Some(d) = &self.demos {
            let view = self.ui.demos_view(id!(demos_dialog.dlg));
            view.set_view(
                cx,
                &d.search,
                &d.folder,
                d.can_retry(),
                d.edition(),
                d.parts(),
            );
        }
    }

    pub(in super::super) fn follow_demos(&mut self, cx: &mut Cx) {
        let step = self.demos.as_mut().map(DemosScreen::poll);
        self.after_demos_step(cx, step.unwrap_or(Step::Idle));
    }

    pub(in super::super) fn handle_demos(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(d) = self.demos.as_mut() else {
            return;
        };
        let view = self.ui.demos_view(id!(demos_dialog.dlg));
        let step = match view.action(actions) {
            DemosAction::None => return,
            DemosAction::Close => d.cancel(),
            DemosAction::Search(text) => d.set_search(text),
            DemosAction::Group(row) => d.show_group(row),
            DemosAction::Pick(card) => d.pick(card),
            DemosAction::Folder(text) => d.set_folder(text),
            DemosAction::Browse => ask_path::folder("Where the demo goes")
                .map_or(Step::Idle, |parent| d.put_in(parent)),
            DemosAction::Source => {
                d.source().map(|u| crawrad_runtime::shell::open_url(&u));
                Step::Idle
            }
            DemosAction::Open => d.copy(),
            DemosAction::Retry => d.bring(),
        };
        self.after_demos_step(cx, step);
    }

    fn after_demos_step(&mut self, cx: &mut Cx, step: Step) {
        match step {
            Step::Idle => return,
            Step::Changed => {}
            Step::Closed => self.demos = None,
            Step::Copied(folder) => {
                self.demos = None;
                self.refresh(cx);
                return self.after_saving(cx, AfterSaving::OpenProject(Some(folder)));
            }
        }
        self.refresh(cx);
    }
}
