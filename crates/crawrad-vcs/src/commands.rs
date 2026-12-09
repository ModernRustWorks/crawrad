//! What the source control panel does to the repository (#153).
//!
//! Every one of these runs the person's own `git`, so their hooks and their
//! config apply exactly as they do in a terminal. The IDE is a different
//! way of typing the same commands, never a different git.
//!
//! **Paths are passed after `--`.** A file called `-f` exists, and so does
//! one called `--hard`; without the separator git would read the person's
//! own file name as a flag of its own.

use std::path::Path;

use crawrad_note::note;

/// Stages the paths, so the next commit carries them.
///
/// `git add` and not `git stage`: the same command, and the one every git
/// has had. A deletion is staged by it too -- `--all` is what makes a
/// missing file a staged deletion rather than an error.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it.
#[note("commands-stage")]
pub fn stage(root: &Path, paths: &[String]) -> Result<(), String> {
    git(root, &["add", "--all", "--"], paths)
}

/// Takes the paths out of the next commit, leaving the files alone.
///
/// `git restore --staged` and not `git reset`, because it says what it does
/// and cannot be confused with the `--hard` that throws work away.
///
/// Before the first commit there is nothing to restore the index FROM:
/// `restore --staged` answers `fatal: could not resolve HEAD` -- measured,
/// after I had written the opposite in this very comment. A repository
/// whose first commit has not happened unstages with `rm --cached`, which
/// leaves the file on disk and untracked.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it.
#[note("commands-unstage")]
pub fn unstage(root: &Path, paths: &[String]) -> Result<(), String> {
    match has_head(root) {
        true => git(root, &["restore", "--staged", "--"], paths),
        false => git(root, &["rm", "--cached", "--quiet", "--"], paths),
    }
}

/// Whether the repository has a commit yet.
fn has_head(root: &Path) -> bool {
    let mut command = crawrad_os::process::no_console("git");
    command
        .args(["rev-parse", "--verify", "--quiet", "HEAD"])
        .current_dir(root);
    crawrad_os::process::wait(&mut command).is_ok_and(|o| o.success)
}

/// **Throws away** what is not committed in those paths.
///
/// This is the one command here that destroys the person's work, and it is
/// not undoable by git: the content never reached a commit, so nothing has
/// it. The panel must ask before calling this, by name and by count, and
/// the local history (`crawrad_host::history`) is the only thing that may
/// still hold a copy.
///
/// **Only tracked paths.** `restore` restores from the index, and an
/// untracked file is in no index: git answers `error: pathspec '<name>' did
/// not match any file(s) known to git` and -- measured -- restores NOTHING
/// in the call, not even the tracked paths beside it. A list the panel built
/// from a selection holds both kinds, so splitting it is the caller's job,
/// and `remove_untracked` is the other half.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it.
#[note("commands-discard")]
pub fn discard(root: &Path, paths: &[String]) -> Result<(), String> {
    git(root, &["restore", "--worktree", "--"], paths)
}

/// **Deletes** those untracked files from the disk.
///
/// The other half of discarding, for files git has never seen. `git clean
/// --force` is git's own answer for them, so the person's `core.excludes`
/// and `.gitignore` apply as they would in a terminal.
///
/// Nothing anywhere has a copy of these files: not a commit, not the index,
/// not the stash. The panel asks first, by name and by count.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it.
#[note("commands-remove-untracked")]
pub fn remove_untracked(root: &Path, paths: &[String]) -> Result<(), String> {
    git(root, &["clean", "--force", "--quiet", "--"], paths)
}

/// Commits what is staged, with that message.
///
/// The message goes through a file and not `-m`: a commit message has
/// several lines and the shell is not in the way here, but a message with a
/// quote, a newline or a non-ASCII character in it has broken more
/// integrations than any other field in git. A file has no such questions.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it. An empty
/// message is refused here, before git is run, because git's own refusal
/// mentions an editor the person never opened.
#[note("commands-commit")]
pub fn commit(root: &Path, message: &str) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("a commit needs a message".to_string());
    }
    let file = root.join(".git").join("CRAWRAD_COMMITMSG");
    std::fs::write(&file, message)
        .map_err(|e| format!("could not write the commit message: {e}"))?;
    let path = file.display().to_string();
    let answer = git_out(root, &["commit", "--file", &path, "--cleanup=strip"]);
    // Left behind, the next commit would silently reuse it.
    let _ = std::fs::remove_file(&file);
    answer
}

/// Replaces the last commit with one that also carries what is staged.
///
/// `--amend`, with the message the panel holds, through the same file as an
/// ordinary commit. It REWRITES history: the last commit's hash changes, so
/// a commit already pushed comes back as a conflict for whoever pulled it.
/// The panel says so before it offers this.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it. A repository
/// with no commit yet has nothing to amend, and git says exactly that.
#[note("commands-amend")]
pub fn amend(root: &Path, message: &str) -> Result<String, String> {
    if message.trim().is_empty() {
        return Err("a commit needs a message".to_string());
    }
    let file = root.join(".git").join("CRAWRAD_COMMITMSG");
    std::fs::write(&file, message)
        .map_err(|e| format!("could not write the commit message: {e}"))?;
    let path = file.display().to_string();
    let answer = git_out(
        root,
        &["commit", "--amend", "--file", &path, "--cleanup=strip"],
    );
    let _ = std::fs::remove_file(&file);
    answer
}

/// **The file as the last commit has it**, for the editor's change bars.
///
/// `HEAD:<path>` and not `:<path>`: the index is what the next commit will
/// carry, and a bar that disappeared the moment a change was staged would be
/// saying "this is committed" about something that is not. The bar means
/// *not in a commit yet*, and it stays until there is one.
///
/// The path is repository-relative with forward slashes, which is how git
/// writes it and how `status` gives it back.
///
/// Nothing, rather than an error, when the file is untracked, when the
/// repository has no commit yet, or when git could not be asked: all three
/// mean the same thing to a change bar, which is *there is no baseline, use
/// the one you had*.
#[note("commands-committed")]
pub fn committed(root: &Path, path: &str) -> Option<String> {
    git_out(root, &["show", &format!("HEAD:{path}")]).ok()
}

/// The subject line of the last commit, for the panel to show.
///
/// # Errors
///
/// A phrase for the status bar; a repository before its first commit has
/// no last commit, and that is one of them.
#[note("commands-last-commit")]
pub fn last_commit(root: &Path) -> Result<String, String> {
    git_out(root, &["log", "-1", "--format=%s"]).map(|s| s.trim().to_string())
}

/// Runs git with `args`, then `paths`, and keeps only the verdict.
fn git(root: &Path, args: &[&str], paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        // Not an error, and not a call either: `git add --` with no path
        // stages nothing and says nothing, and the panel asking for nothing
        // is an empty selection, not a failure.
        return Ok(());
    }
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).args(paths).current_dir(root);
    verdict(command, args)
}

/// Runs git and gives what it printed.
fn git_out(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).current_dir(root);
    let outcome =
        crawrad_os::process::wait(&mut command).map_err(|e| format!("git could not run: {e}"))?;
    if outcome.success {
        return Ok(outcome.stdout);
    }
    Err(said(&outcome, args))
}

fn verdict(mut command: std::process::Command, args: &[&str]) -> Result<(), String> {
    let outcome =
        crawrad_os::process::wait(&mut command).map_err(|e| format!("git could not run: {e}"))?;
    if outcome.success {
        return Ok(());
    }
    Err(said(&outcome, args))
}

/// What git said when it refused, or the command when it said nothing.
///
/// Two shapes, both measured. A hard refusal starts with `fatal:` or
/// `error:` and that line IS the answer. A soft one is a little report
/// whose verdict is the LAST line: `git commit` with nothing staged prints
///
/// ```text
/// On branch main
/// nothing to commit, working tree clean
/// ```
///
/// and taking the first line told the person their branch's name instead of
/// what went wrong.
fn said(outcome: &crawrad_os::process::Outcome, args: &[&str]) -> String {
    let text = outcome.merged();
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(hard) = lines
        .iter()
        .find(|l| l.starts_with("fatal:") || l.starts_with("error:"))
    {
        return (*hard).to_string();
    }
    match lines.last() {
        Some(verdict) => (*verdict).to_string(),
        None => format!("git {} failed", args.first().copied().unwrap_or("command")),
    }
}

#[cfg(test)]
#[path = "test/commands/test.rs"]
mod test;
