//! **A merge conflict is settled in the editor** (#153), as in other editors:
//! above each `<<<<<<<` a lens row offers to keep this branch's side, the
//! incoming one, or both, and a click rewrites the clash in the buffer as one
//! undo step.
//!
//! The clash is read by [`crawrad_vcs::conflict`], the same reader the
//! `scm.resolve` tool uses, so the editor and an agent settle a conflict the
//! same way. Nothing is staged: the file is resolved in the buffer, and
//! staging it is how git is told so -- a decision of its own.

use crawrad_vcs::conflict::{Conflicted, Take};

/// The titles of a conflict's lens row, in the order a click counts them.
pub const TITLES: [&str; 3] = [
    "Accept Current Change",
    "Accept Incoming Change",
    "Accept Both Changes",
];

const TAKES: [Take; 3] = [Take::Ours, Take::Theirs, Take::Both];

/// Cheap enough to ask on every event: a buffer without git's marker has no
/// conflict, and is not parsed.
fn may_conflict(text: &str) -> bool {
    text.contains("<<<<<<<")
}

/// One lens row over the `<<<<<<<` line of every clash in `text`
/// (zero-based, as the editor counts).
pub fn rows(text: &str) -> Vec<(usize, String)> {
    let mut rows = Vec::new();
    if may_conflict(text) {
        let row = TITLES.join(" | ");
        for clash in Conflicted::parse(text).clashes() {
            rows.push((clash.start.saturating_sub(1), row.clone()));
        }
    }
    rows
}

/// The buffer after the click on title `segment` of the row over `line`, or
/// `None` when no clash starts on that line -- the row was the language
/// server's, and is its to answer.
pub fn resolve(text: &str, line: usize, segment: usize) -> Option<String> {
    if !may_conflict(text) {
        return None;
    }
    let found = Conflicted::parse(text);
    let which = found
        .clashes()
        .iter()
        .position(|clash| clash.start.saturating_sub(1) == line)?;
    let take = *TAKES.get(segment)?;
    Some(found.take(which, take))
}

/// [`resolve`] over `text`, in the shape the editor's lens click takes.
pub fn settle(text: &str) -> impl Fn(usize, usize) -> Option<String> + '_ {
    move |line, segment| resolve(text, line, segment)
}

#[cfg(test)]
#[path = "test/conflict_lens/test.rs"]
mod tests;
