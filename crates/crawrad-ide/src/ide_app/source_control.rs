use crawrad_actions::Panel;
use makepad_code_editor::source_control_view::{
    SourceControlAction, SourceControlViewRef, SourceControlViewWidgetRefExt,
};
use makepad_widgets::*;

use crawrad_runtime_makepad::segment_list::drawn_rects;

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
                self.source_control.commit_way_at(at).map(|said| {
                    self.status = Some(said);
                    self.change_tracker = Default::default();
                    self.rebase_change_bars(cx);
                })
            }
            SourceControlAction::Commit => self.source_control.commit().map(|said| {
                self.status = Some(said);
                // Every change bar measured against the commit before this
                // one: they all have to be read from git again.
                self.change_tracker = Default::default();
                self.rebase_change_bars(cx);
            }),
            // The branch menu reads git when it opens, so a branch made in a
            // terminal beside the IDE is there.
            SourceControlAction::BranchMenu => match self.source_control.branches_open {
                true => {
                    self.source_control.close_branches();
                    Ok(())
                }
                false => self.source_control.open_branches(),
            },
            SourceControlAction::FindBranch(text) => {
                self.source_control.new_branch = text;
                Ok(())
            }
            SourceControlAction::SwitchTo(at) => {
                self.source_control.switch_at(at).map(|said| {
                    if !said.is_empty() {
                        self.status = Some(said);
                    }
                    // Every change bar was measured against the commit of
                    // the branch we were on: on another branch they all
                    // have to be read from git again.
                    self.change_tracker = Default::default();
                    self.rebase_change_bars(cx);
                })
            }
            SourceControlAction::StartBranch => self.source_control.start_branch().map(|said| {
                self.status = Some(said);
                self.change_tracker = Default::default();
                self.rebase_change_bars(cx);
            }),
            SourceControlAction::HistoryMenu => self.source_control.toggle_history(),
            SourceControlAction::SharesMenu => {
                match self.source_control.shares_open {
                    true => self.source_control.close_shares(),
                    false => self.source_control.open_shares(),
                }
                Ok(())
            }
            // Pull, Push and Sync reach the remote, so the bars are measured
            // against a commit that may have moved under them.
            SourceControlAction::Share(at) => self.source_control.share_at(at).map(|said| {
                if !said.is_empty() {
                    self.status = Some(said);
                }
                self.change_tracker = Default::default();
                self.rebase_change_bars(cx);
            }),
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

    /// **A Source Control tool an agent called** (#153), through the same
    /// model the panel uses. `None` when `name` is not one.
    ///
    /// A tool that changed the repository repaints the panel and re-reads
    /// the change bars, exactly as the button that does the same would.
    pub(super) fn scm_tool(
        &mut self,
        cx: &mut Cx,
        name: &str,
        args: &serde_json::Value,
    ) -> Option<Result<serde_json::Value, String>> {
        use crawrad_host::source_control_tool as tool;
        if !tool::TOOLS.contains(&name) {
            return None;
        }
        // The panel may never have been opened: read git first.
        if self.source_control.root().is_none() {
            let root = self.raiz_do_projeto();
            if let Err(why) = self.source_control.open(&root) {
                return Some(Err(why));
            }
        }
        let answer = tool::run(&mut self.source_control, name, args)?;
        if !tool::reads_only(name) {
            self.change_tracker = Default::default();
            self.rebase_change_bars(cx);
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

    pub(super) fn source_control_json(&self, cx: &Cx) -> serde_json::Value {
        let view = self.sc_view();
        let rects = drawn_rects(
            cx,
            &view.portal_list(),
            view.rows_count(),
            &view.captured_rects(),
        );
        serde_json::from_str(&view.rows_json_with_rects(&rects)).unwrap_or_default()
    }
}
