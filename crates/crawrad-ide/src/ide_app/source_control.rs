use crawrad_actions::Panel;
use makepad_code_editor::source_control_view::{
    SourceControlAction, SourceControlViewRef, SourceControlViewWidgetRefExt,
};
use makepad_widgets::*;

use crawrad_runtime_makepad::segment_list::drawn_rects;

use crawrad_host::source_control_tool::{self as scm, Answer};
use serde_json::Value;

use super::{IdeApp, layout};

impl IdeApp {
    pub(super) fn sc_view(&self) -> SourceControlViewRef {
        let tab = self.dock().item(layout::tab_of(Panel::SourceControl));
        tab.source_control_view(id!(sc_view))
    }

    /// Asks git about the open project, and paints what it said.
    pub(super) fn refresh_source_control(&mut self, cx: &mut Cx) {
        let root = self.raiz_do_projeto();
        if let Err(why) = self.source_control.open(&root) {
            self.status = Some(why);
        }
        self.paint_source_control(cx);
    }

    pub(super) fn paint_source_control(&mut self, cx: &mut Cx) {
        let (head, rows) = (
            self.source_control.view_head(),
            self.source_control.view_rows(),
        );
        let ways = self.source_control.view_ways();
        let branches = self.source_control.view_branches();
        let left_over = self.source_control.branches_left_over();
        let shares = self.source_control.view_shares();
        let view = self.sc_view();
        view.set_view(cx, head, rows);
        view.set_message(cx, &self.source_control.message);
        view.set_ways(cx, &ways, self.source_control.ways_open);
        view.set_shares(cx, &shares, self.source_control.shares_open);
        view.set_branches(cx, &branches, &left_over, self.source_control.branches_open);
        view.set_find_branch(cx, &self.source_control.new_branch);
        let (commits, note, open) = self.source_control.history_view();
        view.set_history(cx, &commits, &note, open);
    }

    pub(super) fn source_control_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let answer = match self.sc_view().action(actions) {
            SourceControlAction::None => return,
            SourceControlAction::Refresh => return self.refresh_source_control(cx),
            SourceControlAction::Clone => return self.execute_action(cx, "scm.clone"),
            SourceControlAction::Message(text) => {
                self.source_control.message = text;
                Ok(())
            }
            SourceControlAction::WaysMenu => {
                self.source_control.ways_open = !self.source_control.ways_open;
                Ok(())
            }
            SourceControlAction::CommitWay(at) => {
                self.source_control.ways_open = false;
                let done = self.source_control.commit_way_at(at);
                done.map(|said| self.after_git(cx, said))
            }
            SourceControlAction::Commit => {
                let done = self.source_control.commit();
                done.map(|said| self.after_git(cx, said))
            }
            SourceControlAction::BranchMenu => self.source_control.toggle_branches(),
            SourceControlAction::FindBranch(text) => {
                self.source_control.new_branch = text;
                Ok(())
            }
            SourceControlAction::SwitchTo(at) => {
                let done = self.source_control.switch_at(at);
                done.map(|said| self.after_git(cx, said))
            }
            SourceControlAction::StartBranch => {
                let done = self.source_control.start_branch();
                done.map(|said| self.after_git(cx, said))
            }
            SourceControlAction::HistoryMenu => self.source_control.toggle_history(),
            SourceControlAction::SharesMenu => self.source_control.toggle_shares(),
            SourceControlAction::Share(at) => {
                let done = self.source_control.share_at(at);
                done.map(|said| self.after_git(cx, said))
            }
            SourceControlAction::Fold(at) => {
                self.source_control.fold_at(at);
                Ok(())
            }
            // A row is a CHANGE, so what it opens is the change: the commit
            // on the left, the working file on the right. Opening the plain
            // file was the one thing in the owner's reference the panel did
            // not do (#153, 08/12/2026).
            SourceControlAction::Open(at) => {
                if let Some(file) = self.source_control.file_at(at) {
                    self.open_against_commit(cx, file);
                }
                Ok(())
            }
            SourceControlAction::Primary(at) => match self.source_control.primary_at(at) {
                Some((action, paths)) => self.source_control.act(action, &paths),
                None => Ok(()),
            },
            // The button only ASKS: the panel's own bar carries the question.
            SourceControlAction::Discard(at) => {
                self.source_control.ask_discard(at);
                Ok(())
            }
            SourceControlAction::DiscardNow => self.source_control.discard_now(),
            SourceControlAction::Keep => {
                self.source_control.keep();
                Ok(())
            }
        };
        if let Err(why) = answer {
            self.status = Some(why);
        }
        self.paint_source_control(cx);
    }

    /// After git moved what the change bars are measured against -- a
    /// commit, another branch, the remote -- says what git said, and reads
    /// every bar from git again.
    fn after_git(&mut self, cx: &mut Cx, said: String) {
        if !said.is_empty() {
            self.status = Some(said);
        }
        self.change_tracker = Default::default();
        self.rebase_change_bars(cx);
    }

    /// An `scm.*` tool an agent called (#153): the panel's own model answers.
    pub(super) fn scm_tool(&mut self, cx: &mut Cx, name: &str, args: &Value) -> Option<Answer> {
        let root = self.raiz_do_projeto();
        let (answer, wrote) = scm::run_in(&mut self.source_control, &root, name, args)?;
        if wrote {
            self.after_git(cx, String::new());
            self.paint_source_control(cx);
        }
        Some(answer)
    }

    /// Reads the baseline of the file in front from git again, and redraws
    /// its bars.
    fn rebase_change_bars(&mut self, cx: &mut Cx) {
        if let Some(file) = self.editavel.clone() {
            self.change_tracker.forget(&file);
            let base =
                (self.source_control.baseline(&file)).unwrap_or_else(|| self.base_na_vista.clone());
            self.change_tracker.remember(&file, &base);
        }
        self.refresh_change_bars(cx);
    }

    pub(super) fn source_control_json(&mut self, cx: &Cx) -> serde_json::Value {
        let root = self.raiz_do_projeto();
        let _ = scm::ready(&mut self.source_control, &root);
        let view = self.sc_view();
        let rects = drawn_rects(
            cx,
            &view.portal_list(),
            view.rows_count(),
            &view.captured_rects(),
        );
        scm::view_json(&self.source_control, &rects)
    }
}
