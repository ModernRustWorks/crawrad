//! The branch and the changed files, from `git status --porcelain=v2`.

use std::path::{Path, PathBuf};

use crawrad_note::note;

/// What happened to one side of a file: the index, or the working tree.
///
/// `Untracked` and `Ignored` are neither, strictly — git reports them on
/// their own lines. They are here because the panel shows them in the same
/// list and the question it asks of every row is the same one.
#[note("status-state")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Unchanged,
    Added,
    Modified,
    Deleted,
    Renamed,
    Copied,
    TypeChanged,
    Untracked,
    Ignored,
}

impl State {
    /// The letter git writes for this state in the two-character field.
    fn of(letter: u8) -> Self {
        match letter {
            b'A' => Self::Added,
            b'M' => Self::Modified,
            b'D' => Self::Deleted,
            b'R' => Self::Renamed,
            b'C' => Self::Copied,
            b'T' => Self::TypeChanged,
            // `.` is git's own spelling of "nothing on this side", and so is
            // anything unknown: a letter a future git adds must not be read
            // as a change we can name.
            _ => Self::Unchanged,
        }
    }

    /// The single letter the panel shows, as git spells it.
    #[note("status-state-letter")]
    pub fn letter(self) -> &'static str {
        match self {
            Self::Unchanged => " ",
            Self::Added => "A",
            Self::Modified => "M",
            Self::Deleted => "D",
            Self::Renamed => "R",
            Self::Copied => "C",
            Self::TypeChanged => "T",
            Self::Untracked => "U",
            Self::Ignored => "I",
        }
    }
}

/// One file git has something to say about.
#[note("status-change")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Relative to the repository root, as git writes it: forward slashes.
    pub path: String,
    /// Where a rename or a copy came from.
    pub from: Option<String>,
    /// What is staged.
    pub index: State,
    /// What is only on disk.
    pub worktree: State,
    /// A merge left this file with both sides in it.
    pub conflicted: bool,
}

impl Change {
    /// Whether anything about this file is staged for the next commit.
    #[note("status-change-staged")]
    pub fn staged(&self) -> bool {
        !self.conflicted && self.index != State::Unchanged && self.index != State::Untracked
    }
}

/// What the repository looks like right now.
#[note("status-status")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// The checked-out branch, or nothing when the head is detached.
    pub branch: Option<String>,
    /// `origin/main`, when the branch has an upstream.
    pub upstream: Option<String>,
    /// Commits this branch has that the upstream does not, and the reverse.
    pub ahead: u32,
    pub behind: u32,
    /// A repository before its first commit: a branch, and nothing to be
    /// ahead or behind of.
    pub unborn: bool,
    /// Every file with something to report, in git's own order.
    pub changes: Vec<Change>,
}

impl Status {
    /// Whether there is anything at all to commit or to clean up.
    #[note("status-status-dirty")]
    pub fn dirty(&self) -> bool {
        !self.changes.is_empty()
    }

    /// The files a merge left with both sides in them.
    #[note("status-status-conflicted")]
    pub fn conflicted(&self) -> Vec<&Change> {
        self.changes.iter().filter(|c| c.conflicted).collect()
    }
}

/// Reads `git status --porcelain=v2 --branch` output.
///
/// The format's own guarantee is that a reader may skip lines it does not
/// know, so anything unrecognised is skipped rather than guessed at.
#[note("status-parse")]
pub fn parse(text: &str) -> Status {
    let mut status = Status::default();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        match line.split_once(' ') {
            Some(("#", rest)) => header(&mut status, rest),
            Some(("1", rest)) => ordinary(&mut status, rest),
            Some(("2", rest)) => renamed(&mut status, rest),
            Some(("u", rest)) => unmerged(&mut status, rest),
            Some(("?", path)) => status.changes.push(Change {
                path: path.to_string(),
                from: None,
                index: State::Untracked,
                worktree: State::Untracked,
                conflicted: false,
            }),
            Some(("!", path)) => status.changes.push(Change {
                path: path.to_string(),
                from: None,
                index: State::Ignored,
                worktree: State::Ignored,
                conflicted: false,
            }),
            _ => {}
        }
    }
    status
}

/// `# branch.head main`, `# branch.ab +1 -2`, and the rest.
fn header(status: &mut Status, rest: &str) {
    let Some((key, value)) = rest.split_once(' ') else {
        return;
    };
    match key {
        // `(detached)` is git's own word, and it is not a branch name.
        "branch.head" => status.branch = (value != "(detached)").then(|| value.to_string()),
        "branch.upstream" => status.upstream = Some(value.to_string()),
        // `(initial)` means a repository with no commit yet.
        "branch.oid" => status.unborn = value == "(initial)",
        "branch.ab" => {
            let mut counts = value.split_whitespace();
            status.ahead = counts
                .next()
                .and_then(|a| a.strip_prefix('+'))
                .and_then(|a| a.parse().ok())
                .unwrap_or(0);
            status.behind = counts
                .next()
                .and_then(|b| b.strip_prefix('-'))
                .and_then(|b| b.parse().ok())
                .unwrap_or(0);
        }
        _ => {}
    }
}

/// `1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>`
fn ordinary(status: &mut Status, rest: &str) {
    let Some((xy, tail)) = rest.split_once(' ') else {
        return;
    };
    // Eight fields before the path, and the path may hold spaces: taking
    // what is left after seven more is the only way to keep a name like
    // `src/my form.rs` whole.
    let Some(path) = after_fields(tail, 6) else {
        return;
    };
    let (index, worktree) = states(xy);
    status.changes.push(Change {
        path: path.to_string(),
        from: None,
        index,
        worktree,
        conflicted: false,
    });
}

/// `2 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <X><score> <path>\t<origPath>`
fn renamed(status: &mut Status, rest: &str) {
    let Some((xy, tail)) = rest.split_once(' ') else {
        return;
    };
    let Some(paths) = after_fields(tail, 7) else {
        return;
    };
    // A TAB, not a space: that is what lets both names hold spaces.
    let (path, from) = match paths.split_once('\t') {
        Some((path, from)) => (path, Some(from.to_string())),
        None => (paths, None),
    };
    let (index, worktree) = states(xy);
    status.changes.push(Change {
        path: path.to_string(),
        from,
        index,
        worktree,
        conflicted: false,
    });
}

/// `u <XY> <sub> <m1> <m2> <m3> <mW> <h1> <h2> <h3> <path>`
fn unmerged(status: &mut Status, rest: &str) {
    let Some((xy, tail)) = rest.split_once(' ') else {
        return;
    };
    let Some(path) = after_fields(tail, 8) else {
        return;
    };
    let (index, worktree) = states(xy);
    status.changes.push(Change {
        path: path.to_string(),
        from: None,
        index,
        worktree,
        conflicted: true,
    });
}

/// What is left of `text` after `count` space-separated fields.
fn after_fields(text: &str, count: usize) -> Option<&str> {
    let mut rest = text;
    for _ in 0..count {
        rest = rest.split_once(' ')?.1;
    }
    Some(rest).filter(|r| !r.is_empty())
}

/// The two-letter field: the index first, the working tree second.
fn states(xy: &str) -> (State, State) {
    let bytes = xy.as_bytes();
    match bytes {
        [x, y, ..] => (State::of(*x), State::of(*y)),
        _ => (State::Unchanged, State::Unchanged),
    }
}

/// The root of the repository the path is in, if any.
///
/// Asked of git and not found by walking up looking for `.git`, because a
/// worktree's `.git` is a FILE, a submodule's points elsewhere, and
/// `GIT_DIR` can say something else entirely. Git knows; we do not.
#[note("status-repo-root")]
pub fn repo_root(inside: &Path) -> Option<PathBuf> {
    let out = run(inside, &["rev-parse", "--show-toplevel"])?;
    let line = out.lines().next()?.trim();
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// What git says about the repository at `root`.
///
/// # Errors
///
/// A phrase for the status bar: git missing, or the folder not a repository.
#[note("status-read")]
pub fn read(root: &Path) -> Result<Status, String> {
    let out = run(root, &["status", "--porcelain=v2", "--branch"])
        .ok_or_else(|| format!("git could not read {}", root.display()))?;
    Ok(parse(&out))
}

/// Runs git in `dir` and gives its standard output, or nothing when it
/// failed — which is the same answer as "this is not a repository".
fn run(dir: &Path, args: &[&str]) -> Option<String> {
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).current_dir(dir);
    let outcome = crawrad_os::process::wait(&mut command).ok()?;
    outcome.success.then_some(outcome.stdout)
}

#[cfg(test)]
#[path = "test/status/test.rs"]
mod test;
