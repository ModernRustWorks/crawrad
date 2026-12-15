//! **The branch's history**: who changed what, and when (#153).
//!
//! The panel until now could say what changed *since* the last commit and
//! nothing about the commits themselves. A person looking at a change asks
//! "what happened before this" before they ask anything else, and the answer
//! was only in a terminal.
//!
//! **The parsing is here and the running is in [`crate::commands`]**, the same
//! split [`crate::status`] uses: a format read from a string can be tested
//! against real `git log` output without a repository, and the fixtures say
//! what git actually wrote rather than what we think it writes.
//!
//! # Why the separators are control bytes
//!
//! `git log --format` writes the fields in the order asked for with whatever
//! is between them. An author's name is `user.config` — it can hold a space,
//! a tab, a pipe, a comma — and a subject is a line of prose. Every printable
//! separator is a separator a person can type into one of the fields, and the
//! parser would split a name in half.
//!
//! So the fields are separated by `%x1f` (UNIT SEPARATOR) and the commits by
//! `-z`, which makes git end each record with a NUL. Neither is a byte a
//! person types.
//!
//! **What this still cannot defend against**, said plainly: a commit message
//! containing a raw `0x1f` would split wrong. git offers no escaping for
//! `--format`, so there is no way to close that hole from here; it is named
//! so nobody has to discover it.

use crawrad_note::note;
/// **One commit**, as the panel lists it.
///
/// The time is kept as the AUTHOR's, in seconds since the epoch, and not as
/// text: a date formatted by git is formatted in git's locale and with git's
/// `log.date`, and the panel would be showing the person's config instead of
/// the panel's own choice. [`ago`] turns it into the phrase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// The full hash, which is what every other git command wants.
    pub hash: String,
    /// The author's name, as git recorded it in the commit.
    pub author: String,
    /// When the author wrote it, in seconds since the epoch.
    pub when: u64,
    /// The first line of the message.
    pub subject: String,
}

impl Commit {
    /// **The short hash**, as the panel shows it.
    ///
    /// Seven characters, which is what git itself abbreviates to in a
    /// repository of this size, and the shortest form a person can paste
    /// back into a command.
    pub fn short(&self) -> &str {
        let end = self.hash.len().min(7);
        &self.hash[..end]
    }
}

/// **What `--format` must be given** for [`parse`] to read the answer.
///
/// It lives beside the parser and not beside the command on purpose: the
/// format and the parser are one decision written in two places, and the
/// place they can disagree is the place they should not be apart.
pub const FORMAT: &str = "%H%x1f%an%x1f%at%x1f%s";

/// What `--format` must be given for [`parse_parents`]: the hash, then the
/// parents' hashes separated by spaces (none for a root commit).
pub const PARENTS_FORMAT: &str = "%H%x1f%P";

/// **Reads what `git log -z --format=`[`PARENTS_FORMAT`] wrote**: each commit
/// and its parents, in the order git listed them -- what the history graph
/// draws its lanes from ([`crate::graph`]).
pub fn parse_parents(text: &str) -> Vec<crate::graph::Node> {
    text.split('\0')
        .filter_map(|record| {
            let (hash, parents) = record.trim_start_matches('\n').split_once('\u{1f}')?;
            let hash = hash.trim();
            let parents = parents.split_whitespace().map(str::to_string).collect();
            (!hash.is_empty()).then(|| (hash.to_string(), parents))
        })
        .collect()
}

/// **Reads what `git log -z --format=`[`FORMAT`] wrote.**
///
/// A record the shape does not fit is DROPPED rather than guessed at: the
/// one thing a history list must not do is attribute a commit to the wrong
/// person. An unborn repository writes nothing, and the answer is an empty
/// list.
pub fn parse(text: &str) -> Vec<Commit> {
    text.split('\0')
        .filter(|record| !record.trim().is_empty())
        .filter_map(one)
        .collect()
}

#[note("log-one")]
fn one(record: &str) -> Option<Commit> {
    let mut fields = record.trim_start_matches('\n').split('\u{1f}');
    let hash = fields.next()?.trim();
    let author = fields.next()?;
    let when = fields.next()?.trim().parse().ok()?;
    let subject = fields.next()?;
    (!hash.is_empty()).then(|| Commit {
        hash: hash.to_string(),
        author: author.to_string(),
        when,
        subject: subject.to_string(),
    })
}

/// **How long ago, in words**, from the seconds that have passed.
///
/// It takes the ELAPSED seconds and not a clock, which is what makes it
/// testable: the caller reads the clock once for the whole list, and the
/// phrase for a given age is the same phrase on every machine and in every
/// test.
///
/// A month here is 30 days and a year 365. That is arithmetic nobody reads as
/// arithmetic — the row says `3 months ago` to tell a person roughly how far
/// back they are looking, and the exact date is in the hash's own commit.
///
/// Seconds are never shown. Between a commit made now and one made forty
/// seconds ago there is no decision for anyone to take, and `40 seconds ago`
/// in a list is noise that changes every frame.
pub fn ago(elapsed: u64) -> String {
    const MINUTE: u64 = 60;
    const HOUR: u64 = 60 * MINUTE;
    const DAY: u64 = 24 * HOUR;
    const WEEK: u64 = 7 * DAY;
    const MONTH: u64 = 30 * DAY;
    const YEAR: u64 = 365 * DAY;
    let (count, unit) = match elapsed {
        e if e < MINUTE => return "just now".to_string(),
        e if e < HOUR => (e / MINUTE, "minute"),
        e if e < DAY => (e / HOUR, "hour"),
        e if e < WEEK => (e / DAY, "day"),
        e if e < MONTH => (e / WEEK, "week"),
        e if e < YEAR => (e / MONTH, "month"),
        e => (e / YEAR, "year"),
    };
    let s = match count {
        1 => "",
        _ => "s",
    };
    format!("{count} {unit}{s} ago")
}

/// **The seconds between `when` and now**, and zero when `when` is ahead.
///
/// A commit dated in the future is not exotic: a machine with a wrong clock
/// writes one, and so does a rebase that carries an author date from
/// somewhere else. Subtracting the other way round would print `55 years ago`
/// from an unsigned wrap, so the future reads as `just now`.
pub fn elapsed_since(when: u64, now: u64) -> u64 {
    now.saturating_sub(when)
}

/// **Now**, in seconds since the epoch, for the caller that has to read a
/// clock to turn [`Commit::when`] into a phrase.
///
/// A clock before the epoch answers 0, which makes every commit read as
/// being in the future, which [`elapsed_since`] already shows as `just now`.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
#[path = "test/log/test.rs"]
mod test;
