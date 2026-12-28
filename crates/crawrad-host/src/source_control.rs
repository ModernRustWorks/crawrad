//! The source control panel: what git says, arranged for drawing (#153).
//!
//! The model owns the three lists, the collapse state, the commit message
//! and the selection. The shell draws what `lines` returns and calls `act`
//! and `commit`; it decides nothing about git.
//!
//! Reading and writing both go through `crawrad-vcs`, which runs the
//! person's own `git`. Nothing here parses git output.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crawrad_note::note;
use crawrad_vcs::commands;
use crawrad_vcs::status::{self, Change, State, Status};

/// The three lists the panel shows, in the order it shows them.
///
/// The order is not cosmetic: a conflict blocks the commit, so it is read
/// first; what is staged is what the next commit will contain; what is only
/// on disk comes last.
#[note("source-control-group")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Files a merge left with both sides in them.
    Merge,
    /// What the next commit will contain.
    Staged,
    /// What changed on disk and is not staged, plus untracked files.
    Unstaged,
}

impl Group {
    /// Every group, in the order the panel draws them.
    pub const ALL: [Group; 3] = [Group::Merge, Group::Staged, Group::Unstaged];

    /// The heading the panel writes above the list.
    #[note("source-control-group-title")]
    pub fn title(self) -> &'static str {
        match self {
            Self::Merge => "MERGE CHANGES",
            Self::Staged => "STAGED CHANGES",
            Self::Unstaged => "CHANGES",
        }
    }
}

/// One file in one group, ready to draw.
///
/// The same file appears in two groups when part of it is staged and part is
/// not — `index` and `worktree` both carry a change. That is a real state of
/// a repository, and hiding one half of it would make the panel lie about
/// what the next commit contains.
#[note("source-control-filerow")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// Relative to the repository root, as git writes it: forward slashes.
    pub path: String,
    /// The file name alone.
    pub name: String,
    /// The folders above it, without a trailing slash; empty at the root.
    pub folder: String,
    /// The single letter git uses for what happened, for this group's side.
    pub letter: &'static str,
    /// Where a rename or a copy came from.
    pub from: Option<String>,
    /// Which list this row belongs to.
    pub group: Group,
}

impl FileRow {
    /// Whether this row is part of the next commit.
    #[note("source-control-filerow-staged")]
    pub fn staged(&self) -> bool {
        self.group == Group::Staged
    }
}

/// What the panel draws, top to bottom.
#[note("source-control-line")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A group heading, with how many files it holds.
    Head {
        group: Group,
        count: usize,
        collapsed: bool,
    },
    /// One file under the heading above it.
    File(FileRow),
}

/// What a button on a row or a heading does.
#[note("source-control-action")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Put the change into the next commit.
    Stage,
    /// Take the change out of the next commit, keeping it on disk.
    Unstage,
    /// Throw the change away and put the file back as the last commit left it.
    Discard,
}

impl Action {
    /// Whether the panel must ask before doing this.
    ///
    /// Discard is the only one that destroys work, and it destroys work that
    /// git has no copy of. The question belongs to the panel, and this is
    /// here so the panel cannot forget which action needs it.
    #[note("source-control-action-asks-first")]
    pub fn asks_first(self) -> bool {
        self == Self::Discard
    }
}

/// Why the Commit button cannot be pressed.
///
/// A grey button nobody can explain is a defect, so the panel always has a
/// sentence to show next to it.
#[note("source-control-blocked")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blocked {
    /// The open folder is not in a repository.
    NoRepository,
    /// A merge is unfinished; git itself refuses to commit in this state.
    Conflicts(usize),
    /// Nothing is staged, so the commit would be empty.
    NothingStaged,
    /// The message is empty or only whitespace.
    NoMessage,
}

impl Blocked {
    /// The sentence the panel shows beside the button.
    #[note("source-control-blocked-say")]
    pub fn say(&self) -> String {
        match self {
            Self::NoRepository => "This folder is not in a git repository.".to_string(),
            Self::Conflicts(1) => {
                "One file still has a conflict. Resolve it, then stage it.".to_string()
            }
            Self::Conflicts(n) => {
                format!("{n} files still have conflicts. Resolve them, then stage them.")
            }
            Self::NothingStaged => "Nothing is staged, so the commit would be empty.".to_string(),
            Self::NoMessage => "Write a commit message.".to_string(),
        }
    }
}

/// The ways of committing the panel offers, in the order it lists them.
///
/// The shape comes from the reference the owner gave (08/12/2026): one
/// button with a menu beside it. Two of them work; the other two are named
/// here on purpose rather than hidden, because what is taken off the screen
/// is what gets forgotten -- they are the next brick of #153 and they say so
/// when pressed.
#[note("source-control-commitway")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitWay {
    /// A new commit with what is staged.
    Plain,
    /// Replace the last commit, keeping its parents.
    Amend,
    /// Commit, then push to the upstream.
    AndPush,
    /// Commit, then pull and push.
    AndSync,
}

impl CommitWay {
    /// Every way, in the order the menu lists them.
    pub const ALL: [CommitWay; 4] = [
        CommitWay::Plain,
        CommitWay::Amend,
        CommitWay::AndPush,
        CommitWay::AndSync,
    ];

    /// What the menu row says.
    #[note("source-control-commitway-label")]
    pub fn label(self) -> &'static str {
        match self {
            Self::Plain => "Commit",
            Self::Amend => "Commit (Amend)",
            Self::AndPush => "Commit & Push",
            Self::AndSync => "Commit & Sync",
        }
    }

    /// Whether this one does anything yet.
    ///
    /// All four do, since 08/12/2026. It stays because the panel has to be
    /// able to offer a way it cannot yet perform without silently doing
    /// nothing -- which is what the next one will need.
    #[note("source-control-commitway-is-wired")]
    pub fn is_wired(self) -> bool {
        true
    }

    /// What the panel warns before doing it, when it has to warn.
    ///
    /// Amending rewrites history: the last commit's hash changes, and a
    /// commit already pushed comes back as a conflict for whoever pulled it.
    #[note("source-control-commitway-warning")]
    pub fn warning(self) -> Option<&'static str> {
        match self {
            Self::Amend => Some(
                "This replaces the last commit. If it is already pushed, \
                 everyone who pulled it gets a conflict.",
            ),
            _ => None,
        }
    }
}

/// What the panel can do with the remote.
///
/// Without a commit of its own: until now the only way out of the IDE was `Commit & Push`: a person with
/// nothing to commit could not pull, which is the ordinary first act of a
/// working day.
#[note("source-control-shareway")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareWay {
    /// Bring the upstream in.
    Pull,
    /// Send this branch out, publishing it if the remote has never seen it.
    Push,
    /// Bring in, then send out.
    Sync,
}

impl ShareWay {
    /// Every way, in the order the menu lists them.
    pub const ALL: [ShareWay; 3] = [ShareWay::Pull, ShareWay::Push, ShareWay::Sync];

    /// What the menu row says, for a branch the remote already has.
    #[note("source-control-shareway-label")]
    pub fn label(self) -> &'static str {
        match self {
            Self::Pull => "Pull",
            Self::Push => "Push",
            Self::Sync => "Sync",
        }
    }
}

/// The panel's whole state.
#[note("source-control")]
#[derive(Debug, Clone, Default)]
pub struct SourceControl {
    root: Option<PathBuf>,
    status: Status,
    collapsed: BTreeSet<Group>,
    /// What the person typed in the message box.
    pub message: String,
    /// Which drawn line is selected, as an index into `lines`.
    pub selected: Option<usize>,
    /// What a Discard is waiting to be confirmed for.
    pending: Option<Vec<String>>,
    /// Whether the menu of ways to commit is open.
    pub ways_open: bool,
    /// Whether the menu of branches is open.
    pub branches_open: bool,
    /// The branches as git last gave them, read when the menu opens.
    branches: Vec<String>,
    /// What the person typed as the name of a branch to start.
    pub new_branch: String,
    /// Whether the menu of ways to reach the remote is open.
    pub shares_open: bool,
    /// Whether the branch's history is open.
    pub history_open: bool,
    /// The commits as git last gave them, read when the history opens.
    history: Vec<crawrad_vcs::log::Commit>,
    /// The graph's lanes beside each commit of `history`, in its order.
    graph: Vec<crawrad_vcs::graph::Row>,
    /// The caret line's blame, kept between frames (see [`crate::line_blame`]).
    caret_blame: crate::line_blame::LineBlame,
    /// The folder git was last asked about, so a project opened by any way
    /// is followed without asking git again on every frame.
    opened_for: Option<PathBuf>,
}

impl SourceControl {
    /// Points the panel at a folder, and reads what git says about it.
    ///
    /// A folder outside a repository is not an error: the panel says so and
    /// every action refuses. This is the ordinary state of a new project
    /// before `git init`.
    ///
    /// # Errors
    ///
    /// When the folder IS in a repository and git could not be asked.
    #[note("source-control-open")]
    pub fn open(&mut self, folder: &Path) -> Result<(), String> {
        self.opened_for = Some(folder.to_path_buf());
        self.root = status::repo_root(folder);
        self.status = Status::default();
        self.selected = None;
        if self.root.is_some() {
            return self.refresh();
        }
        Ok(())
    }

    /// Asks git again, keeping the message, the collapse state and the folder.
    ///
    /// # Errors
    ///
    /// When git could not be run or answered with an error.
    #[note("source-control-refresh")]
    pub fn refresh(&mut self) -> Result<(), String> {
        let Some(root) = self.root.clone() else {
            return Ok(());
        };
        self.status = status::read(&root)?;
        let lines = self.lines().len();
        if let Some(at) = self.selected
            && at >= lines
        {
            self.selected = lines.checked_sub(1);
        }
        Ok(())
    }

    /// The repository this panel is showing.
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// The folder this panel was last opened for.
    #[note("source-control-opened-for")]
    pub fn opened_for(&self) -> Option<&Path> {
        self.opened_for.as_deref()
    }

    /// What git last said.
    pub fn status(&self) -> &Status {
        &self.status
    }

    /// Feeds the model a status directly, for a caller that already has one.
    #[note("source-control-show")]
    pub fn show(&mut self, root: PathBuf, status: Status) {
        self.root = Some(root);
        self.status = status;
    }

    /// The name beside the branch icon.
    #[note("source-control-head")]
    pub fn head(&self) -> String {
        match (&self.root, &self.status.branch) {
            (None, _) => "(no repository)".to_string(),
            (Some(_), Some(branch)) => branch.clone(),
            // git writes `(detached)` where a name goes, and so do we: the
            // parentheses are what tell the person it is not a branch name.
            (Some(_), None) => "(detached)".to_string(),
        }
    }

    /// How far the branch is from its upstream, in words.
    ///
    /// Nothing when there is no upstream, when the branch has no commit yet,
    /// or when it is level with the upstream — a panel that says "0 ahead,
    /// 0 behind" is spending a line to say nothing.
    #[note("source-control-tracking")]
    pub fn tracking(&self) -> Option<String> {
        if self.status.unborn || self.status.upstream.is_none() {
            return None;
        }
        match (self.status.ahead, self.status.behind) {
            (0, 0) => None,
            (ahead, 0) => Some(format!("{ahead} ahead")),
            (0, behind) => Some(format!("{behind} behind")),
            (ahead, behind) => Some(format!("{ahead} ahead, {behind} behind")),
        }
    }

    /// The one sentence the panel shows when there is no list to draw.
    #[note("source-control-nothing-to-show")]
    pub fn nothing_to_show(&self) -> Option<String> {
        if self.root.is_none() {
            return Some(Blocked::NoRepository.say());
        }
        if self.status.dirty() {
            return None;
        }
        if self.status.unborn {
            return Some("Nothing is committed yet, and nothing has changed.".to_string());
        }
        Some("Nothing has changed since the last commit.".to_string())
    }

    /// The files in one group, in git's own order.
    #[note("source-control-rows")]
    pub fn rows(&self, group: Group) -> Vec<FileRow> {
        self.status
            .changes
            .iter()
            .filter_map(|change| row_of(change, group))
            .collect()
    }

    /// The paths in one group, for a heading's button.
    #[note("source-control-paths")]
    pub fn paths(&self, group: Group) -> Vec<String> {
        self.rows(group).into_iter().map(|row| row.path).collect()
    }

    /// Everything the panel draws, top to bottom.
    ///
    /// A group with no files is not drawn at all, heading included: there is
    /// nothing to say about it, and three empty headings above one changed
    /// file read as a form rather than a list.
    #[note("source-control-lines")]
    pub fn lines(&self) -> Vec<Line> {
        let mut lines = Vec::new();
        for group in Group::ALL {
            let rows = self.rows(group);
            if rows.is_empty() {
                continue;
            }
            let collapsed = self.collapsed.contains(&group);
            lines.push(Line::Head {
                group,
                count: rows.len(),
                collapsed,
            });
            if !collapsed {
                lines.extend(rows.into_iter().map(Line::File));
            }
        }
        lines
    }

    /// Folds a group away, or opens it again.
    #[note("source-control-toggle")]
    pub fn toggle(&mut self, group: Group) {
        if !self.collapsed.insert(group) {
            self.collapsed.remove(&group);
        }
    }

    /// Whether a group is folded away.
    pub fn is_collapsed(&self, group: Group) -> bool {
        self.collapsed.contains(&group)
    }

    /// Moves the selection by `by` drawn lines, stopping at the ends.
    #[note("source-control-move-selection")]
    pub fn move_selection(&mut self, by: i64) {
        let last = match self.lines().len() {
            0 => {
                self.selected = None;
                return;
            }
            n => (n - 1) as i64,
        };
        let from = self.selected.unwrap_or(0) as i64;
        self.selected = Some(from.saturating_add(by).clamp(0, last) as usize);
    }

    /// Does one of the three actions on some paths, then asks git again.
    ///
    /// # Errors
    ///
    /// When there is no repository, or when git refused — the message is
    /// git's own.
    #[note("source-control-act")]
    pub fn act(&mut self, action: Action, paths: &[String]) -> Result<(), String> {
        let Some(root) = self.root.clone() else {
            return Err(Blocked::NoRepository.say());
        };
        match action {
            Action::Stage => commands::stage(&root, paths)?,
            Action::Unstage => commands::unstage(&root, paths)?,
            Action::Discard => {
                // Two commands, because git has two answers. `restore` works
                // from the index and an untracked file is in no index: git
                // refuses the WHOLE call, so one new file in the selection
                // would leave every other file untouched and the panel
                // showing an error about a pathspec. Measured, with a real
                // repository, in `src/test/source_control/test.rs`.
                let (tracked, fresh) = self.split_by_tracking(paths);
                commands::discard(&root, &tracked)?;
                commands::remove_untracked(&root, &fresh)?;
            }
        }
        self.refresh()
    }

    /// Splits paths into the ones git tracks and the ones it has never seen.
    ///
    /// By what git last said, not by what is on disk: the panel acts on the
    /// list it is showing.
    #[note("source-control-split-by-tracking")]
    pub fn split_by_tracking(&self, paths: &[String]) -> (Vec<String>, Vec<String>) {
        let fresh: BTreeSet<&str> = self
            .status
            .changes
            .iter()
            .filter(|change| change.worktree == State::Untracked)
            .map(|change| change.path.as_str())
            .collect();
        let mut tracked = Vec::new();
        let mut untracked = Vec::new();
        for path in paths {
            match fresh.contains(path.as_str()) {
                true => untracked.push(path.clone()),
                false => tracked.push(path.clone()),
            }
        }
        (tracked, untracked)
    }

    /// Why Commit cannot be pressed, or nothing when it can.
    /// Why that way of committing cannot be pressed, or nothing when it can.
    ///
    /// Amending carries the last commit's content, so an empty index is not
    /// in its way: rewording is a real use of it.
    #[note("source-control-blocked-for")]
    pub fn blocked_for(&self, way: CommitWay) -> Option<Blocked> {
        match (self.blocked(), way) {
            (Some(Blocked::NothingStaged), CommitWay::Amend) => {
                self.message.trim().is_empty().then_some(Blocked::NoMessage)
            }
            (other, _) => other,
        }
    }

    #[note("source-control-blocked-now")]
    pub fn blocked(&self) -> Option<Blocked> {
        if self.root.is_none() {
            return Some(Blocked::NoRepository);
        }
        let conflicts = self.status.conflicted().len();
        if conflicts > 0 {
            return Some(Blocked::Conflicts(conflicts));
        }
        if self.rows(Group::Staged).is_empty() {
            return Some(Blocked::NothingStaged);
        }
        if self.message.trim().is_empty() {
            return Some(Blocked::NoMessage);
        }
        None
    }

    /// Commits what is staged, clears the message and asks git again.
    ///
    /// Returns what git printed about the new commit.
    ///
    /// # Errors
    ///
    /// With the sentence from `blocked` when the commit is not allowed, and
    /// with git's own message when git refused.
    #[note("source-control-commit")]
    pub fn commit(&mut self) -> Result<String, String> {
        self.commit_by(CommitWay::Plain)
    }

    /// Commits one of the ways the menu offers.
    ///
    /// Amending is allowed with nothing staged -- rewording the last commit
    /// is a real use of it -- so only the plain one needs something to
    /// carry.
    ///
    /// # Errors
    ///
    /// With the sentence from `blocked` when the commit is not allowed, with
    /// a sentence saying so when the way is not wired yet, and with git's own
    /// message when git refused.
    #[note("source-control-commit-by")]
    pub fn commit_by(&mut self, way: CommitWay) -> Result<String, String> {
        if !way.is_wired() {
            // Unreachable while every way is wired, and it has to stay
            // reachable-by-construction: the sentence names no brick,
            // because the last one it named was finished and the sentence
            // went on claiming otherwise.
            return Err(format!("{} is not wired yet.", way.label()));
        }
        if let Some(why) = self.blocked_for(way) {
            return Err(why.say());
        }
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        let said = match way {
            CommitWay::Amend => commands::amend(&root, &self.message)?,
            _ => commands::commit(&root, &self.message)?,
        };
        self.message.clear();
        // The commit is MADE from here on. Whatever the remote does next,
        // the work is safe and the sentence has to say so, or the person
        // reads "failed" and believes they lost it.
        let shared = match way {
            CommitWay::AndPush => self.share(&root, false),
            CommitWay::AndSync => self.share(&root, true),
            _ => Ok(String::new()),
        };
        self.refresh()?;
        match shared {
            Ok(more) if more.is_empty() => Ok(said),
            Ok(more) => Ok(format!("{said} - {more}")),
            Err(why) => Err(format!("committed, and then {why}")),
        }
    }

    /// **Opens the menu of branches**, reading them from git first.
    ///
    /// Read on opening and not kept: a branch made or deleted in a terminal
    /// beside the IDE is the ordinary case, and a menu answering from a list
    /// it read minutes ago offers a branch that is gone.
    ///
    /// # Errors
    ///
    /// Without a repository, and with git's own words when it could not be
    /// asked. The menu then stays shut, because an empty menu says nothing
    /// about why.
    #[note("source-control-open-branches")]
    pub fn open_branches(&mut self) -> Result<(), String> {
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        self.branches = commands::branches(&root)?;
        self.branches_open = true;
        Ok(())
    }

    /// Shuts the menu of branches, and forgets what the person was typing.
    #[note("source-control-close-branches")]
    pub fn close_branches(&mut self) {
        self.branches_open = false;
        self.new_branch.clear();
    }

    /// The branches the menu shows, ready to paint: `(name, this is the one
    /// we are on)`.
    ///
    /// What the person typed in the box filters them, because the menu draws
    /// a fixed number of rows and a repository with forty branches must
    /// still be able to reach the fortieth. The same box names a branch to
    /// start, which is the box the reference puts there too: a name that
    /// matches nothing is a name that is free.
    #[note("source-control-view-branches")]
    pub fn view_branches(&self) -> Vec<(String, bool)> {
        let here = self.status.branch.clone().unwrap_or_default();
        self.matching_branches()
            .into_iter()
            .take(BRANCH_ROWS)
            .map(|name| (name.clone(), *name == here))
            .collect()
    }

    /// The branches the filter keeps, in git's order.
    fn matching_branches(&self) -> Vec<&String> {
        let typed = self.new_branch.trim().to_lowercase();
        self.branches
            .iter()
            .filter(|name| typed.is_empty() || name.to_lowercase().contains(&typed))
            .collect()
    }

    /// What the menu says about the branches it had no room for.
    ///
    /// Empty when there are none. It exists because a menu that silently
    /// stops at its last row looks like a repository with that many
    /// branches, and the person stops looking for the one that is missing.
    #[note("source-control-branches-left-over")]
    pub fn branches_left_over(&self) -> String {
        let hidden = self.matching_branches().len().saturating_sub(BRANCH_ROWS);
        match hidden {
            0 => String::new(),
            1 => "1 more - type to find it".to_string(),
            many => format!("{many} more - type to find them"),
        }
    }

    /// **Moves to the branch the menu row at that index names.**
    ///
    /// # Errors
    ///
    /// With git's own words -- above all the refusal about work that would
    /// be lost, which only the person can resolve -- and with nothing to say
    /// when the index is past the menu: a row that is not there was not
    /// pressed.
    #[note("source-control-switch-at")]
    pub fn switch_at(&mut self, at: usize) -> Result<String, String> {
        // Into the rows the menu DREW, which is the filtered list: indexing
        // the whole list would move to a branch the person cannot see.
        let Some((name, _)) = self.view_branches().get(at).cloned() else {
            return Ok(String::new());
        };
        if Some(&name) == self.status.branch.as_ref() {
            // Already here. git would say so too, and more obscurely.
            self.close_branches();
            return Ok(format!("already on {name}"));
        }
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        let said = commands::switch_to(&root, &name)?;
        self.close_branches();
        self.refresh()?;
        Ok(match said.is_empty() {
            true => format!("on {name}"),
            false => said,
        })
    }

    /// **Starts the branch the person named, and moves to it.**
    ///
    /// # Errors
    ///
    /// Said out loud when the name is blank -- a button that does nothing
    /// because a box is empty teaches nothing -- and with git's own words
    /// when git refused the name.
    #[note("source-control-start-branch")]
    pub fn start_branch(&mut self) -> Result<String, String> {
        let name = self.new_branch.trim().to_string();
        if name.is_empty() {
            return Err("a branch needs a name".to_string());
        }
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        let said = commands::switch_new(&root, &name)?;
        self.close_branches();
        self.refresh()?;
        Ok(match said.is_empty() {
            true => format!("on {name}"),
            false => said,
        })
    }

    /// **Opens the menu of ways to reach the remote.**
    #[note("source-control-open-shares")]
    pub fn open_shares(&mut self) {
        self.shares_open = true;
    }

    /// Closes it.
    #[note("source-control-close-shares")]
    pub fn close_shares(&mut self) {
        self.shares_open = false;
    }

    #[note("source-control-open-history")]
    pub fn open_history(&mut self) -> Result<(), String> {
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        self.history = commands::history(&root, HISTORY_ROWS + 1)?;
        // Read with the same order and count: row i of the graph is the
        // lanes of commit i of the list.
        let nodes = commands::history_parents(&root, HISTORY_ROWS + 1)?;
        self.graph = crawrad_vcs::graph::rows(&nodes);
        self.history_open = true;
        Ok(())
    }

    #[note("source-control-close-history")]
    pub fn close_history(&mut self) {
        self.history_open = false;
    }

    #[note("source-control-toggle-history")]
    pub fn toggle_history(&mut self) -> Result<(), String> {
        match self.history_open {
            true => {
                self.close_history();
                Ok(())
            }
            false => self.open_history(),
        }
    }

    /// **Reads git again when the project is another folder** than the one
    /// it was last asked about, by any way the project was opened. Once per
    /// change, so it costs nothing on the frames in between; a folder outside
    /// git is remembered too, and not asked about again.
    pub fn follow(&mut self, project: &Path) {
        if self.opened_for.as_deref() != Some(project) {
            // Outside git is not an error, and a git that cannot be asked is
            // said by the panel when it is shown, which reads again.
            let _ = self.open(project);
        }
    }

    /// **What the editor writes after its lines**: the debugger's values
    /// when a program is stopped in this file, and otherwise who last
    /// touched the caret's line (#153).
    ///
    /// The debugger wins because both use the same place after the line,
    /// and while stepping, what a line holds now is the question.
    pub fn beside_lines(
        &mut self,
        stop: (Option<usize>, Vec<(usize, String)>),
        (project, file): (&Path, &Path),
        (caret, unsaved): (Option<usize>, bool),
    ) -> (Option<usize>, Vec<(usize, String)>) {
        self.follow(project);
        let (Some(line), (None, true)) = (caret, (stop.0, stop.1.is_empty())) else {
            return stop;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        let at = (self.root.as_deref(), self.relative(file));
        let said = self.caret_blame.text(at, file, line, unsaved, now);
        (None, said.map(|s| vec![(line, s)]).unwrap_or_default())
    }

    /// The branch control: opens the menu (reading git, so a branch made in
    /// a terminal beside the IDE is there) or shuts it.
    ///
    /// # Errors
    ///
    /// As [`SourceControl::open_branches`].
    pub fn toggle_branches(&mut self) -> Result<(), String> {
        match self.branches_open {
            true => {
                self.close_branches();
                Ok(())
            }
            false => self.open_branches(),
        }
    }

    /// The remote control: opens the menu of ways to reach it, or shuts it.
    ///
    /// # Errors
    ///
    /// Never; a `Result` so the panel treats every menu alike.
    pub fn toggle_shares(&mut self) -> Result<(), String> {
        match self.shares_open {
            true => self.close_shares(),
            false => self.open_shares(),
        }
        Ok(())
    }

    #[note("source-control-history-view")]
    pub fn history_view(&self) -> (Vec<HistoryParts>, String, bool) {
        let note = match self.nothing_in_history() {
            empty if empty.is_empty() => self.history_left_over(),
            nothing => nothing,
        };
        (self.view_history(), note, self.history_open)
    }

    #[note("source-control-view-history")]
    pub fn view_history(&self) -> Vec<HistoryParts> {
        let now = crawrad_vcs::log::now();
        // Every row as wide as the widest, so the hashes stand in one column
        // whatever the graph does beside them.
        let width = (self.graph.iter().take(HISTORY_ROWS))
            .map(|row| row.width)
            .max()
            .unwrap_or(0);
        self.history
            .iter()
            .take(HISTORY_ROWS)
            .enumerate()
            .map(|(i, commit)| {
                let ago = crawrad_vcs::log::ago(crawrad_vcs::log::elapsed_since(commit.when, now));
                let row = self.graph.get(i).cloned().unwrap_or_default();
                let lanes = (width, row.node, row.up, row.down, row.joins);
                (
                    commit.short().to_string(),
                    commit.subject.clone(),
                    format!("{} - {ago}", commit.author),
                    lanes,
                )
            })
            .collect()
    }

    #[note("source-control-history-left-over")]
    pub fn history_left_over(&self) -> String {
        match self.history.len() > HISTORY_ROWS {
            true => "older commits are not shown yet".to_string(),
            false => String::new(),
        }
    }

    #[note("source-control-nothing-in-history")]
    pub fn nothing_in_history(&self) -> String {
        match self.history.is_empty() {
            true => "nothing has been committed yet".to_string(),
            false => String::new(),
        }
    }

    /// Why this way cannot run now, in a sentence, or nothing.
    ///
    /// A greyed row nobody can explain is a defect, so every refusal here
    /// carries its own words -- the same rule the Commit button follows.
    #[note("source-control-blocked-share")]
    pub fn blocked_share(&self, way: ShareWay) -> Option<String> {
        if self.root.is_none() {
            return Some(Blocked::NoRepository.say());
        }
        if self.status.unborn {
            return Some("Nothing is committed yet, so there is nothing to send.".to_string());
        }
        if self.status.branch.is_none() {
            return Some("A detached head has no branch to send or to follow.".to_string());
        }
        // Pull and Sync both start by bringing the upstream in, and a branch
        // the remote has never seen has no upstream to bring in from. Push
        // is the way OUT of that state, so it is the one that stays live.
        if self.status.upstream.is_none() && way != ShareWay::Push {
            return Some("Not on the remote yet. Publish it first.".to_string());
        }
        None
    }

    /// The menu's rows, ready to paint.
    ///
    /// Each one is `(label, why it cannot run)`, the second empty when it can.
    ///
    /// Push reads **Publish Branch** while the remote has never seen this
    /// branch, because that is what pressing it does: it sends the branch and
    /// sets it to follow the remote copy. A row whose word does not match
    /// what happens is how a person learns not to trust the panel.
    #[note("source-control-view-shares")]
    pub fn view_shares(&self) -> Vec<(String, String)> {
        let fresh = self.status.upstream.is_none();
        ShareWay::ALL
            .iter()
            .map(|&way| {
                let label = match (way, fresh) {
                    (ShareWay::Push, true) => "Publish Branch".to_string(),
                    _ => way.label().to_string(),
                };
                (label, self.blocked_share(way).unwrap_or_default())
            })
            .collect()
    }

    /// **Runs the way the menu drew at that index.**
    ///
    /// # Errors
    ///
    /// With the row's own refusal when it is not allowed, and with git's
    /// words when git refused.
    #[note("source-control-share-at")]
    pub fn share_at(&mut self, at: usize) -> Result<String, String> {
        let Some(way) = ShareWay::ALL.get(at).copied() else {
            return Ok(String::new());
        };
        if let Some(why) = self.blocked_share(way) {
            return Err(why);
        }
        let root = self
            .root
            .clone()
            .ok_or_else(|| Blocked::NoRepository.say())?;
        let said = match way {
            ShareWay::Pull => {
                commands::pull(&root).map_err(|why| format!("the pull failed: {why}"))?;
                "pulled".to_string()
            }
            ShareWay::Push => self
                .send_out(&root)
                .map_err(|why| format!("the push failed: {why}"))?,
            ShareWay::Sync => self.share(&root, true)?,
        };
        self.close_shares();
        self.refresh()?;
        Ok(said)
    }
}

/// How many branches the menu draws.
///
/// The menu has a fixed set of rows, like the menu of commit ways: a list
/// that grows without bound inside a drop-down either runs off the panel or
/// needs a scroller of its own, and neither is what a person reaching for a
/// branch wants. The box above the rows filters, so the rows it cannot show
/// are still reachable -- by typing, which is how the reference does it too.
pub const BRANCH_ROWS: usize = 12;

/// How many commits the history draws.
///
/// The same count as the branch menu and for the same reason: a list that
/// grows without bound inside a drop-down runs off the panel. Unlike the
/// branches there is no box to filter by yet, so what is past the twelfth is
/// named by `history_left_over` instead of being reachable -- which is the
/// honest state of this brick.
pub const HISTORY_ROWS: usize = 12;

/// How many characters of a folder the panel's row has room for.
///
/// How many characters of the FOLDER's font a row has room for.
///
/// Measured on the running IDE, five times, and not chosen: a 400-pixel
/// panel draws about this much beside the letter and the two buttons.
///
/// It matters because the text that does not fit WRAPS -- this Makepad
/// decides wrapping by the box and does not read `wrap:` on a label -- and a
/// wrapped folder grows the row and climbs over the one above it. The row
/// asks for `Fit`, so what does not fit must not be sent.
///
/// The folder gets what the name leaves, and nothing when the name leaves
/// nothing.
pub const ROW_ROOM: usize = 36;

/// How many characters of the NAME a row has room for.
///
/// The name used to be left whole -- "it is the thing the person is looking
/// for" -- and that was wrong, measured on the running IDE on 09/12/2026
/// with the note files of this very repository: a 48-character name ate the
/// row, took the Discard and Stage buttons off the panel with it, and ran
/// under the scroll bar. A name nobody can act on is worse than a name with
/// its head cut off.
///
/// Measured against a 400-pixel panel, the name drawn in the code font at
/// 9.0 beside the letter, the two buttons and the folder.
pub const NAME_ROOM: usize = 28;

/// What one character of the name costs in the folder's characters.
///
/// The name is drawn in the code font at 9.0 and the folder in the plain one
/// at 8.0, so counting both as one character each let a long name push the
/// buttons off the panel -- measured, with the Stage button of the longest
/// row cut in half.
pub const NAME_WEIGHT: usize = 4;

/// The folder's room on a row whose name is `name`.
#[note("source-control-folder-room")]
pub fn folder_room(name: &str) -> usize {
    ROW_ROOM.saturating_sub(name.chars().count() * NAME_WEIGHT / 3)
}

/// **The name as the row shows it**: the end of it, with the rest replaced.
///
/// The END, as for the folder, because that is the part that tells files
/// apart -- two notes of one module share everything but their tail, and
/// the extension is at the end too.
///
/// The whole name stays in `FileRow::path`, which is what the MCP read and
/// every command use.
#[note("source-control-short-name")]
pub fn short_name(name: &str) -> String {
    let count = name.chars().count();
    if count <= NAME_ROOM {
        return name.to_string();
    }
    let keep: String = name.chars().skip(count - NAME_ROOM + 1).collect();
    format!("\u{2026}{keep}")
}

/// The folder as the row shows it: the end of it, with the rest replaced.
///
/// The END, because that is the part that tells files apart -- a dozen
/// crates all start `crates/`. The whole path stays in `FileRow::path`,
/// which is what the MCP read and every command use.
#[note("source-control-short-folder")]
pub fn short_folder(folder: &str, room: usize) -> String {
    if folder.chars().count() <= room {
        return folder.to_string();
    }
    // A mark on its own says nothing, and a mark plus two letters says less
    // than the space it costs.
    if room < 6 {
        return String::new();
    }
    // One character for the mark, and never a negative tail.
    let keep = room.saturating_sub(1);
    let tail: String = folder
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("\u{2026}{tail}")
}

/// What the panel's head shows: `(branch, tracking, why Commit is blocked,
/// Commit enabled, the sentence that replaces the list, the Discard
/// question)`.
pub type HeadParts = (String, String, String, bool, String, String);

/// One drawn line, as the view paints it: `(heading, text, note, letter,
/// folded, selected, staged, a Discard is offered)`.
pub type RowParts = (bool, String, String, String, bool, bool, bool, bool);

/// One row of the history: `(short hash, subject, who and how long ago)`.
/// The lanes are `(width, node, up, down, joins)`, as
/// [`crawrad_vcs::graph::Row`] has them, with the width of the widest row.
pub type HistoryParts = (String, String, String, Lanes);

/// One row of the history graph, in the shape the panel draws.
pub type Lanes = (usize, usize, Vec<usize>, Vec<usize>, Vec<usize>);

impl SourceControl {
    /// The head, ready to paint.
    #[note("source-control-view-head")]
    pub fn view_head(&self) -> HeadParts {
        let blocked = self.blocked();
        (
            self.head(),
            self.tracking().unwrap_or_default(),
            blocked.as_ref().map(Blocked::say).unwrap_or_default(),
            blocked.is_none(),
            self.nothing_to_show().unwrap_or_default(),
            self.question().unwrap_or_default(),
        )
    }

    /// Every drawn line, ready to paint.
    #[note("source-control-view-rows")]
    pub fn view_rows(&self) -> Vec<RowParts> {
        self.lines()
            .into_iter()
            .enumerate()
            .map(|(at, line)| {
                let selected = self.selected == Some(at);
                match line {
                    Line::Head {
                        group,
                        count,
                        collapsed,
                    } => (
                        true,
                        group.title().to_string(),
                        count.to_string(),
                        String::new(),
                        collapsed,
                        selected,
                        group == Group::Staged,
                        group == Group::Unstaged,
                    ),
                    Line::File(row) => {
                        let staged = row.staged();
                        // The folder is measured against the name the row
                        // will SHOW, not the one on disk: a cut name leaves
                        // room the folder may have.
                        let name = short_name(&row.name);
                        let room = folder_room(&name);
                        (
                            false,
                            name,
                            short_folder(&row.folder, room),
                            row.letter.to_string(),
                            false,
                            selected,
                            staged,
                            row.group == Group::Unstaged,
                        )
                    }
                }
            })
            .collect()
    }

    /// **What the editor's change bars should measure against**: the file as
    /// the last commit has it.
    ///
    /// Nothing when the file is outside this repository, when it has never
    /// been committed, or when there is no repository at all -- and nothing
    /// is the right answer for all three, because the bars then keep the
    /// baseline they already had.
    #[note("source-control-baseline")]
    pub fn baseline(&self, file: &Path) -> Option<String> {
        commands::committed(self.root.as_ref()?, &self.relative(file)?)
    }

    /// **The committed side of a file, ready to be compared**: its text, and
    /// when that commit was made.
    ///
    /// This is what a click on a row in the panel opens against the working
    /// file. It differs from `baseline` on purpose in the one case that
    /// matters here: a file the commit does not have comes back as an EMPTY
    /// side rather than as nothing, because every line of a new file is an
    /// added line, and that is a diff -- while a change bar with no baseline
    /// has nothing to draw and must keep the one it had.
    ///
    /// Nothing only when there is no repository, or when the file is outside
    /// it: there is then no commit to compare against at all.
    #[note("source-control-committed-side")]
    pub fn committed_side(&self, file: &Path) -> Option<(String, Option<u64>)> {
        let root = self.root.as_deref()?;
        let path = self.relative(file)?;
        let text = commands::committed(root, &path).unwrap_or_default();
        Some((text, commands::committed_at(root, &path)))
    }

    /// A path as git writes it: relative to the root, with forward slashes.
    ///
    /// The separator is not cosmetic -- `git show HEAD:src\a.rs` finds
    /// nothing on Windows, and finding nothing is indistinguishable from a
    /// file that was never committed.
    #[note("source-control-relative")]
    pub fn relative(&self, file: &Path) -> Option<String> {
        let root = self.root.as_deref()?;
        let inside = match file.strip_prefix(root) {
            Ok(rest) => rest.to_path_buf(),
            // **The same folder has two spellings.** macOS answers
            // `/private/var/...` for a path under `/var/...`, which is a
            // symlink, and Windows can hand back an 8.3 short name. git
            // gives one spelling and the editor the other, and a plain
            // prefix comparison then says "outside the repository" about
            // a file that is inside it -- the change bars go quiet and
            // nothing says why. Measured on the CI of both.
            Err(_) => real(file).strip_prefix(real(root)).ok()?.to_path_buf(),
        };
        Some(inside.to_string_lossy().replace('\\', "/"))
    }

    /// The menu of ways to commit, ready to paint.
    #[note("source-control-view-ways")]
    pub fn view_ways(&self) -> Vec<(String, String, bool)> {
        CommitWay::ALL
            .into_iter()
            .map(|way| {
                (
                    way.label().to_string(),
                    way.warning().unwrap_or_default().to_string(),
                    way.is_wired() && self.blocked_for(way).is_none(),
                )
            })
            .collect()
    }

    /// Commits the way the menu row at that index names.
    ///
    /// # Errors
    ///
    /// As `commit_by`, and with nothing to say when the index is past the
    /// menu -- a row that is not there was not pressed.
    #[note("source-control-commit-way-at")]
    pub fn commit_way_at(&mut self, at: usize) -> Result<String, String> {
        let Some(way) = CommitWay::ALL.get(at).copied() else {
            return Ok(String::new());
        };
        self.commit_by(way)
    }

    /// Sends the branch out, and brings the other side in first when asked.
    ///
    /// Pull BEFORE push, never after: a push that is refused because the
    /// upstream moved is the ordinary case, and asking the person to press
    /// again for something the IDE could have done is the kind of errand a
    /// panel exists to spare them.
    ///
    /// # Errors
    ///
    /// With git's own words, and with the step it stopped on named: the
    /// commit is already made when this runs.
    #[note("source-control-share")]
    fn share(&self, root: &Path, bring_in_first: bool) -> Result<String, String> {
        // There is nothing to bring in from a branch the remote has never
        // seen, and asking git for it only produces a refusal about missing
        // tracking information. The commit is already made at this point:
        // the sentence has to describe what happened, not what was asked.
        let brought = bring_in_first && self.status.upstream.is_some();
        if brought {
            commands::pull(root).map_err(|why| format!("the pull failed: {why}"))?;
        }
        let sent = self
            .send_out(root)
            .map_err(|why| format!("the push failed: {why}"))?;
        Ok(match brought {
            true => format!("pulled and {sent}"),
            false => sent,
        })
    }

    /// **Sends the branch out, publishing it when it is new.**
    ///
    /// Publishing, that is, when the remote has never seen this branch.
    ///
    /// A branch started in the IDE has no upstream -- `git switch --create`
    /// writes none -- and a plain `git push` on it fails with `fatal: The
    /// current branch <name> has no upstream branch`, exit 128. Measured.
    /// Without this, the panel could create a branch it could not publish,
    /// and the way out was to go and type git in a terminal.
    ///
    /// # Errors
    ///
    /// git's own words when git refused. Our own sentence for the two cases
    /// git cannot decide: no remote at all, and more than one remote, where
    /// which one to publish to is the person's choice and not ours.
    #[note("source-control-send-out")]
    fn send_out(&self, root: &Path) -> Result<String, String> {
        if self.status.upstream.is_some() {
            commands::push(root)?;
            return Ok("pushed".to_string());
        }
        let Some(branch) = self.status.branch.clone() else {
            return Err("a detached head has no branch to publish".to_string());
        };
        match commands::remotes(root)?.as_slice() {
            [] => Err("this repository has no remote to publish to".to_string()),
            [only] => {
                commands::publish(root, only, &branch)?;
                Ok(format!("published {branch} to {only}"))
            }
            many => Err(format!(
                "this repository has {} remotes, so git cannot guess which one to publish {branch} to",
                many.len()
            )),
        }
    }

    /// The drawn line at that index.
    #[note("source-control-at")]
    pub fn at(&self, at: usize) -> Option<Line> {
        self.lines().into_iter().nth(at)
    }

    /// The file a drawn line is about, for opening it in the editor.
    ///
    /// Nothing for a heading, and nothing for a file git says is gone: there
    /// is no file on disk to open.
    #[note("source-control-file-at")]
    pub fn file_at(&self, at: usize) -> Option<PathBuf> {
        let Line::File(row) = self.at(at)? else {
            return None;
        };
        let gone = row.letter == State::Deleted.letter();
        let full = self.root.as_ref()?.join(&row.path);
        match gone {
            true => None,
            false => Some(full),
        }
    }

    /// Folds the heading at that line, if it is one.
    #[note("source-control-fold-at")]
    pub fn fold_at(&mut self, at: usize) {
        if let Some(Line::Head { group, .. }) = self.at(at) {
            self.toggle(group);
        }
    }

    /// What the main button of that line does, and to what.
    ///
    /// Staging is also how a conflict is marked resolved -- that is git's own
    /// answer, and the panel does not invent a second one.
    #[note("source-control-primary-at")]
    pub fn primary_at(&self, at: usize) -> Option<(Action, Vec<String>)> {
        let (group, paths) = match self.at(at)? {
            Line::Head { group, .. } => (group, self.paths(group)),
            Line::File(row) => (row.group, vec![row.path.clone()]),
        };
        let action = match group {
            Group::Staged => Action::Unstage,
            Group::Merge | Group::Unstaged => Action::Stage,
        };
        Some((action, paths))
    }

    /// Asks the question a Discard needs, and holds what it is about.
    ///
    /// Only the unstaged list: what is staged is unstaged first, which is one
    /// click and the reversible one, and a conflicted file is resolved rather
    /// than thrown away.
    #[note("source-control-ask-discard")]
    pub fn ask_discard(&mut self, at: usize) -> bool {
        let paths = match self.at(at) {
            Some(Line::Head {
                group: Group::Unstaged,
                ..
            }) => self.paths(Group::Unstaged),
            Some(Line::File(row)) if row.group == Group::Unstaged => vec![row.path],
            _ => return false,
        };
        if paths.is_empty() {
            return false;
        }
        self.pending = Some(paths);
        true
    }

    /// The question the panel shows while a Discard waits.
    ///
    /// It names the file when there is one and counts them when there are
    /// more, and it says what cannot be undone, because nothing anywhere
    /// holds a copy of what this throws away.
    #[note("source-control-question")]
    pub fn question(&self) -> Option<String> {
        let paths = self.pending.as_ref()?;
        let what = match paths.as_slice() {
            [one] => format!("Throw away the changes in {one}?"),
            many => format!("Throw away the changes in {} files?", many.len()),
        };
        Some(format!("{what} Nothing can bring them back."))
    }

    /// Does the Discard the question was about.
    ///
    /// # Errors
    ///
    /// When git refused, with git's own words. Nothing waiting is not an
    /// error: it is a second click on a question already answered.
    #[note("source-control-discard-now")]
    pub fn discard_now(&mut self) -> Result<(), String> {
        let Some(paths) = self.pending.take() else {
            return Ok(());
        };
        self.act(Action::Discard, &paths)
    }

    /// Drops the question, keeping the files.
    #[note("source-control-keep")]
    pub fn keep(&mut self) {
        self.pending = None;
    }
}

/// The path as the file system spells it, or the path itself when it cannot
/// be asked -- a file that is not there has no other spelling.
fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The row a change makes in one group, when it belongs there.
#[note("source-control-row-of")]
pub fn row_of(change: &Change, group: Group) -> Option<FileRow> {
    let state = match group {
        Group::Merge => {
            if !change.conflicted {
                return None;
            }
            // Both sides carry letters for a conflict (`AA`, `UU`), and
            // neither is the answer: what the row says is that the file is
            // unmerged.
            State::Untracked
        }
        // A conflicted file is in the merge list and nowhere else: it is
        // neither staged nor an ordinary edit on disk.
        Group::Staged if change.conflicted => return None,
        Group::Unstaged if change.conflicted => return None,
        Group::Staged => {
            if !change.staged() {
                return None;
            }
            change.index
        }
        Group::Unstaged => {
            if change.worktree == State::Unchanged {
                return None;
            }
            change.worktree
        }
    };
    // git reports a whole untracked FOLDER as ONE entry, with a trailing
    // slash: `?? .crawrad/`. Splitting that on the last slash leaves the name
    // empty and draws a row with nothing on it -- measured on the running IDE
    // (09/12/2026). The folder IS the thing being reported, so it is the
    // name, and the slash stays on it to say which of the two it is.
    let whole = change.path.trim_end_matches('/');
    let (folder, name) = match whole.rsplit_once('/') {
        Some((folder, name)) => (folder.to_string(), name.to_string()),
        None => (String::new(), whole.to_string()),
    };
    let name = match change.path.ends_with('/') {
        true => format!("{name}/"),
        false => name,
    };
    Some(FileRow {
        path: change.path.clone(),
        name,
        folder,
        letter: state.letter(),
        from: change.from.clone(),
        group,
    })
}

#[cfg(test)]
#[path = "test/source_control/test.rs"]
mod tests;
