//! **Which lines differ from the committed ones**, for the editor's gutter (#153).
//!
//! The panel can say *which files* changed since the last commit. Open one of
//! them and the information is gone: the person is looking at four hundred
//! lines with no sign of which eleven they touched. This module answers that,
//! and nothing about drawing.
//!
//! The two texts come from elsewhere: the committed one from
//! [`crate::commands::committed`], which runs `git show`, and the working one
//! from the open buffer. Keeping the comparison here — a function over two
//! strings — is what makes it testable without a repository.
//!
//! # The diff is not ours
//!
//! `similar` is already in this workspace and already does line diffing for
//! the local history view. A second implementation of the same algorithm would
//! be a second set of answers about the same file.
//!
//! # Line endings and the last line
//!
//! A line is compared **without its ending**. `git show` writes what the
//! commit holds, and the open buffer holds what the person's editor and their
//! `core.autocrlf` produced; comparing the endings would paint the whole file
//! on a repository checked out with CRLF. A missing newline at the end of the
//! file is a real difference and git does report it — but it is not a line of
//! *text*, so it does not light up a line here.

use std::path::Path;

use crawrad_note::note;
use similar::{DiffOp, TextDiff};

#[note("gutter-change")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Lines the working file has and the commit did not.
    Added,
    /// Lines standing where committed lines stood, with other text.
    Changed,
    /// Lines the commit had that the working file does not. There is no line
    /// left to paint on, so the mark belongs in the gap ABOVE [`Hunk::start`].
    Removed,
}

#[note("gutter-hunk")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hunk {
    /// What the gutter paints here.
    pub change: Change,
    /// The first working line of the hunk, one-based as the gutter numbers
    /// them. For [`Change::Removed`] it is the line that now sits where the
    /// removed text was — one past the last line when it went from the end.
    pub start: usize,
    /// How many working lines the hunk covers. **Zero** for
    /// [`Change::Removed`], which covers none.
    pub lines: usize,
    /// How many committed lines stood here. **Zero** for [`Change::Added`],
    /// which stands where nothing stood.
    pub committed_lines: usize,
}

impl Hunk {
    #[note("gutter-hunk-covers")]
    pub fn covers(&self, line: usize) -> bool {
        line >= self.start && line < self.start + self.lines
    }
}

#[note("gutter-diff")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diff {
    hunks: Vec<Hunk>,
}

impl Diff {
    #[note("gutter-diff-between")]
    pub fn between(committed: &str, working: &str) -> Diff {
        let old = lines(committed);
        let new = lines(working);
        let diff = TextDiff::from_slices(&old, &new);

        let hunks = diff
            .ops()
            .iter()
            .filter_map(|op| match *op {
                DiffOp::Equal { .. } => None,
                DiffOp::Insert {
                    new_index, new_len, ..
                } => Some(Hunk {
                    change: Change::Added,
                    start: new_index + 1,
                    lines: new_len,
                    committed_lines: 0,
                }),
                DiffOp::Delete {
                    old_len, new_index, ..
                } => Some(Hunk {
                    change: Change::Removed,
                    start: new_index + 1,
                    lines: 0,
                    committed_lines: old_len,
                }),
                DiffOp::Replace {
                    old_len,
                    new_index,
                    new_len,
                    ..
                } => Some(Hunk {
                    change: Change::Changed,
                    start: new_index + 1,
                    lines: new_len,
                    committed_lines: old_len,
                }),
            })
            .collect();

        Diff { hunks }
    }

    #[note("gutter-diff-hunks")]
    pub fn hunks(&self) -> &[Hunk] {
        &self.hunks
    }

    #[note("gutter-diff-is-clean")]
    pub fn is_clean(&self) -> bool {
        self.hunks.is_empty()
    }

    #[note("gutter-diff-change-at")]
    pub fn change_at(&self, line: usize) -> Option<Change> {
        self.hunks
            .iter()
            .find(|hunk| hunk.covers(line))
            .map(|hunk| hunk.change)
    }

    #[note("gutter-diff-removed-above")]
    pub fn removed_above(&self, line: usize) -> usize {
        self.hunks
            .iter()
            .filter(|hunk| hunk.change == Change::Removed && hunk.start == line)
            .map(|hunk| hunk.committed_lines)
            .sum()
    }
}

#[note("gutter-against-commit")]
pub fn against_commit(root: &Path, path: &str, working: &str) -> Diff {
    let committed = crate::commands::committed(root, path).unwrap_or_default();
    Diff::between(&committed, working)
}

#[note("gutter-lines")]
fn lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect::<Vec<_>>()
        .split_last()
        .map(|(last, rest)| {
            let mut all = rest.to_vec();
            if !last.is_empty() {
                all.push(last);
            }
            all
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "test/gutter/test.rs"]
mod test;
