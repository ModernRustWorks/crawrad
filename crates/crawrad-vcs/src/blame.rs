//! **Who last touched each line**, as `git blame` says (#153).
//!
//! The history panel can say what the branch did. It cannot answer the
//! question a person asks with their finger on one line: *why is this here*.
//! Blame is the first half of that answer — the commit — and the history
//! already holds the other half.
//!
//! **The parsing is here and the running is in [`crate::commands`]**, the same
//! split [`crate::status`] and [`crate::log`] use. `--porcelain` is the format
//! git documents for readers, and every shape below was measured from real
//! output rather than guessed at.
//!
//! # The header only comes once per commit
//!
//! A line's record starts with its commit's hash. The *first* time a commit
//! appears, the hash is followed by its author, time and summary; every later
//! line of the same commit carries the hash and nothing else. A parser that
//! expects the fields on every record reads the second line of a file as a
//! commit with no author.
//!
//! # git invents a summary for a line that is not committed
//!
//! An uncommitted line is blamed on forty zeroes, with `author Not Committed
//! Yet` — and a `summary` that reads
//!
//! ```text
//! summary Version of src/lib.rs from src/lib.rs
//! ```
//!
//! That is not a commit message, and shown in a column of commit messages it
//! reads as one. The zero-sha commit is kept here with an EMPTY subject for
//! that reason, and [`Blame::at`] answers `None` for its lines: there is no
//! commit to name.

use std::collections::BTreeMap;

use crate::log::Commit;
use crawrad_note::note;

#[note("blame-uncommitted")]
const UNCOMMITTED: &str = "0000000000000000000000000000000000000000";

#[note("blame-blame")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Blame {
    commits: Vec<Commit>,
    /// Which commit each line belongs to, as an index into `commits`. `None`
    /// is a line the blame did not cover — asking for one line with `-L`
    /// leaves every other line unknown, and unknown is not the same as blamed
    /// on nobody.
    of_line: Vec<Option<usize>>,
}

impl Blame {
    #[note("blame-blame-parse")]
    pub fn parse(text: &str) -> Blame {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut commits: Vec<Commit> = Vec::new();
        let mut of_line: Vec<Option<usize>> = Vec::new();
        let mut building: Option<usize> = None;

        for raw in text.lines() {
            // The content of the line itself is never a field: it is the
            // person's own text, and a line of code reading `author Someone`
            // would otherwise become the author. Closing the record here is a
            // guard against malformed output and nothing a well-formed blame
            // needs -- a header always follows -- so no test below proves it.
            if raw.starts_with('\t') {
                building = None;
                continue;
            }

            if let Some((hash, at)) = record(raw) {
                let index = *seen.entry(hash.to_string()).or_insert_with(|| {
                    commits.push(Commit {
                        hash: hash.to_string(),
                        author: String::new(),
                        when: 0,
                        subject: String::new(),
                    });
                    commits.len() - 1
                });
                if at > of_line.len() {
                    of_line.resize(at, None);
                }
                of_line[at - 1] = Some(index);
                building = Some(index);
                continue;
            }

            let Some(index) = building else { continue };
            let Some((key, value)) = raw.split_once(' ') else {
                continue;
            };
            let commit = &mut commits[index];
            match key {
                "author" => commit.author = value.to_string(),
                "author-time" => commit.when = value.trim().parse().unwrap_or(0),
                // The invented summary of an uncommitted line is dropped, not
                // stored: a column of commit messages must not show it.
                "summary" if commit.hash != UNCOMMITTED => commit.subject = value.to_string(),
                _ => {}
            }
        }

        Blame { commits, of_line }
    }

    #[note("blame-blame-at")]
    pub fn at(&self, line: usize) -> Option<&Commit> {
        let commit = self.commit_of(line)?;
        (commit.hash != UNCOMMITTED).then_some(commit)
    }

    #[note("blame-blame-is-uncommitted")]
    pub fn is_uncommitted(&self, line: usize) -> bool {
        self.commit_of(line)
            .is_some_and(|commit| commit.hash == UNCOMMITTED)
    }

    #[note("blame-blame-lines")]
    pub fn lines(&self) -> usize {
        self.of_line.len()
    }

    #[note("blame-blame-commits")]
    pub fn commits(&self) -> usize {
        self.commits
            .iter()
            .filter(|commit| commit.hash != UNCOMMITTED)
            .count()
    }

    fn commit_of(&self, line: usize) -> Option<&Commit> {
        let index = (*self.of_line.get(line.checked_sub(1)?)?)?;
        self.commits.get(index)
    }
}

#[note("blame-record")]
fn record(line: &str) -> Option<(&str, usize)> {
    let (hash, rest) = line.split_once(' ')?;
    let is_hash = hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit());
    if !is_hash {
        return None;
    }
    let final_line: usize = rest.split(' ').nth(1)?.parse().ok()?;
    (final_line > 0).then_some((hash, final_line))
}

#[cfg(test)]
#[path = "test/blame/test.rs"]
mod test;
