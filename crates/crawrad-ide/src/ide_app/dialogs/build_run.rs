//! The centered build modal dialog: draws live compilation progress for any active build mode.

use super::super::*;

impl IdeApp {
    pub(in super::super) fn draw_build_run(&mut self, cx: &mut Cx) {
        let at_work = self.build.at_work();
        let content = at_work.and_then(|(mode, since)| {
            let target = self.cargo_root_and_member().map(|(r, _)| r.join("target"));
            let (run, passed) = (self.build.run(mode)?, since.elapsed());
            let content = crawrad_project::build_dialog::dialog_content;
            Some(content(run, target.as_deref(), passed))
        });
        // The Build dialog shows its own progress: the centred one would
        // stack a second modal over it.
        let is_open = !self.build.dialog && content.as_ref().is_some_and(|c| c.should_stay_open);
        self.show_veil(cx, id!(build_run_dialog), is_open);
        if !is_open {
            return;
        }
        let Some(c) = content else { return };
        let dlg = self.ui.view(id!(build_run_dialog.dlg));
        dlg.label(id!(run_title)).set_text(cx, &c.title);
        dlg.label(id!(run_action))
            .set_text(cx, c.current_action.as_deref().unwrap_or(""));
        dlg.label(id!(run_counter))
            .set_text(cx, c.counter.as_deref().unwrap_or(""));
        // The track always shows: hiding it left a hole (#403).
        let bar_view = dlg.view(id!(run_bar));
        let w = c
            .fraction
            .map_or(0.0, |f| (bar_view.area().rect(cx).size.x * f).max(2.0));
        dlg.view(id!(run_bar.bar))
            .apply_over(cx, live! { width: (w), height: Fill });
        dlg.label(id!(run_output)).set_text(cx, &c.output_path);
        dlg.label(id!(run_elapsed)).set_text(cx, &c.elapsed);
        dlg.button(id!(run_cancel)).set_text(cx, c.button_label);
    }

    pub(in super::super) fn check_build_run_cancel(&mut self, cx: &mut Cx) {
        let dlg = self.ui.view(id!(build_run_dialog.dlg));
        if !dlg.button(id!(run_cancel)).clicked(&cx.new_actions) {
            return;
        }
        if let Some((_, id, _)) = self.build.running {
            self.build_tasks.cancel(id);
            return;
        }
        self.web_run.cancel();
        self.android_run.cancel();
        self.publishing.cancel();
    }
}
