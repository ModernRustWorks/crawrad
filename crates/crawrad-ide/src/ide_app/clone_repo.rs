//! The Clone Repository dialog (#350).
//! What it says and does is `crawrad_project::clone_repo`; this file draws and answers.

use super::*;
use crawrad_project::clone_repo::{CloneRepo, Step};
use crawrad_project::workspace;

impl IdeApp {
    /// Opens the dialog; with both an address and a folder, git starts at once.
    pub(super) fn ask_clone(&mut self, cx: &mut Cx, url: Option<String>, folder: Option<PathBuf>) {
        if self.clone_repo.as_ref().is_some_and(CloneRepo::is_cloning) {
            return;
        }
        let first = self.welcome.first().map(PathBuf::as_path);
        let start = url.is_some() && folder.is_some();
        let parent = folder.or_else(|| workspace::initial_project_parent(first));
        let mut dialog = CloneRepo::new(&parent.unwrap_or_default());
        dialog.typed(url, None);
        if start {
            dialog.start();
        }
        let dlg = self.ui.view(id!(clone_dialog.dlg));
        dlg.text_input(id!(clone_url)).set_text(cx, &dialog.url);
        dlg.text_input(id!(clone_folder))
            .set_text(cx, &dialog.parent);
        self.clone_repo = Some(dialog);
        self.draw_clone(cx);
    }

    fn draw_clone(&mut self, cx: &mut Cx) {
        let open = self.clone_repo.is_some();
        self.ui.widget(id!(clone_dialog)).set_visible(cx, open);
        if let Some(dialog) = &self.clone_repo {
            let dlg = self.ui.view(id!(clone_dialog.dlg));
            let says = dlg.label(id!(clone_says));
            let ink = if dialog.refused() {
                vec4(1.0, 0.55, 0.50, 1.0)
            } else {
                vec4(0.65, 0.67, 0.69, 1.0)
            };
            says.apply_over(cx, live! { draw_text: { color: (ink) } });
            says.set_text(cx, &dialog.says());
            dlg.button(id!(clone_ok)).set_text(cx, dialog.button());
        }
        self.ui.redraw(cx);
    }

    /// Gives the address the keyboard, and reads what git said.
    pub(super) fn follow_clone(&mut self, cx: &mut Cx) {
        let url = (self.ui.view(id!(clone_dialog.dlg))).text_input(id!(clone_url));
        let Some(dialog) = self.clone_repo.as_mut() else {
            return;
        };
        if dialog.focus {
            dialog.focus = !name_prompt::take_focus(cx, &url, true);
        }
        let step = dialog.poll();
        self.after_clone_step(cx, step);
    }

    pub(super) fn answer_clone(&mut self, cx: &mut Cx, actions: &Actions) {
        let dlg = self.ui.view(id!(clone_dialog.dlg));
        let Some(dialog) = self.clone_repo.as_mut() else {
            return;
        };
        let url = dlg.text_input(id!(clone_url));
        let folder = dlg.text_input(id!(clone_folder));
        let mut step = Step::Idle;
        if !dialog.is_cloning() {
            step = dialog.typed(url.changed(actions), folder.changed(actions));
            if dlg.button(id!(clone_browse)).clicked(actions)
                && let Some(picked) = rfd::FileDialog::new().pick_folder()
            {
                let picked = picked.display().to_string();
                folder.set_text(cx, &picked);
                step = dialog.typed(None, Some(picked));
            }
        }
        let entered = url.returned(actions).is_some() || folder.returned(actions).is_some();
        if entered || dlg.button(id!(clone_ok)).clicked(actions) {
            step = dialog.start();
        }
        let escaped = url.escaped(actions) || folder.escaped(actions);
        if escaped || dlg.button(id!(clone_cancel)).clicked(actions) {
            step = dialog.cancel();
        }
        self.after_clone_step(cx, step);
    }

    fn after_clone_step(&mut self, cx: &mut Cx, step: Step) {
        match step {
            Step::Idle => return,
            Step::Changed => {}
            Step::Closed => self.clone_repo = None,
            Step::Cloned(folder) => {
                self.clone_repo = None;
                self.status = Some(format!("Cloned into {}", folder.display()));
                self.draw_clone(cx);
                return self.after_saving(cx, AfterSaving::OpenProject(Some(folder)));
            }
        }
        self.draw_clone(cx);
    }
}
