//! **Who last touched the caret's line**, written after its end (#153).
//!
//! The editor's answer to "why is this here": the author, how long ago and
//! the commit's subject, in grey after the line the caret is on -- as a
//! modern editor's line blame does. One line, not every line: a column of
//! names beside all the code is noise most of the time.
//!
//! `git blame` costs a process and tens of milliseconds, and the editor asks
//! once a frame, so the blame is kept and read again only when its answer can
//! have changed: another file, the file written to disk, or git's index moved
//! (a commit, a stage, a switch -- from the IDE or from a terminal beside it).
//!
//! **Nothing while the file has unsaved edits.** git blames the file on disk;
//! with lines typed above the caret, the caret's line on screen is not that
//! line on disk, and naming the wrong author is worse than naming none.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crawrad_vcs::blame::Blame;
use crawrad_vcs::log::Commit;

/// What the blame answers was measured against.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    file: PathBuf,
    written: Option<SystemTime>,
    index: Option<SystemTime>,
}

/// The caret line's blame, with the last answer kept.
#[derive(Debug, Clone, Default)]
pub struct LineBlame {
    stamp: Option<Stamp>,
    blame: Option<Blame>,
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl LineBlame {
    /// The text after `line` (zero-based) of `file`, or `None` when there is
    /// nothing honest to say: no repository, a file git does not know, a
    /// buffer with unsaved edits, a line past the end.
    ///
    /// `root` is the repository and `relative` the file inside it, as git
    /// writes it; `now` is seconds since the epoch, given so the words can be
    /// tested.
    pub fn text(
        &mut self,
        (root, relative): (Option<&Path>, Option<String>),
        file: &Path,
        line: usize,
        unsaved: bool,
        now: u64,
    ) -> Option<String> {
        if unsaved {
            return None;
        }
        let root = root?;
        let stamp = Stamp {
            file: file.to_path_buf(),
            written: modified(file),
            index: modified(&root.join(".git").join("index")),
        };
        if self.stamp.as_ref() != Some(&stamp) {
            self.blame = relative.and_then(|path| crawrad_vcs::commands::blame(root, &path).ok());
            self.stamp = Some(stamp);
        }
        let blame = self.blame.as_ref()?;
        let one_based = line + 1;
        let said = match blame.is_uncommitted(one_based) {
            true => "You, not committed yet".to_string(),
            false => say(blame.at(one_based)?, now),
        };
        // The gap the debugger's values keep from the code, so the two read
        // alike; without it the text was measured glued to the line's `{`.
        Some(format!("{GAP}{said}"))
    }

    /// Drops the kept answer: the next ask runs `git blame` again.
    pub fn forget(&mut self) {
        self.stamp = None;
        self.blame = None;
    }
}

/// What separates the text from the end of the code.
pub const GAP: &str = "    ";

/// How much of the subject is shown, cut as the debugger cuts its values.
///
/// Measured on the running IDE: a whole subject after a long line ran past
/// the editor's edge, and the editor WRAPS what is after a line, so the code
/// under it moved down a row.
pub const SUBJECT_CHARS: usize = 50;

/// `Author, 3 days ago • subject`.
pub fn say(commit: &Commit, now: u64) -> String {
    let subject = crate::inline_values::cut(&commit.subject, SUBJECT_CHARS);
    let when = ago(now, commit.when);
    format!("{}, {when} \u{2022} {subject}", commit.author)
}

/// How long ago, in the largest unit that is at least one.
pub fn ago(now: u64, when: u64) -> String {
    let seconds = now.saturating_sub(when);
    const UNITS: [(u64, &str); 6] = [
        (365 * 24 * 3600, "year"),
        (30 * 24 * 3600, "month"),
        (7 * 24 * 3600, "week"),
        (24 * 3600, "day"),
        (3600, "hour"),
        (60, "minute"),
    ];
    for (size, unit) in UNITS {
        let n = seconds / size;
        if n >= 1 {
            let s = if n == 1 { "" } else { "s" };
            return format!("{n} {unit}{s} ago");
        }
    }
    "just now".to_string()
}

#[cfg(test)]
#[path = "test/line_blame/test.rs"]
mod tests;
