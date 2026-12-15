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

/// **When the last commit that touched this file was made.**
///
/// The diff list names each side it can compare against, and names them by
/// date: a side with no date, in a column of dates, reads as a defect rather
/// than as "the commit". `%ct` is the commit time in Unix seconds -- the
/// same clock the local copies are kept on -- so one formatter serves both
/// and the two kinds of side sort together.
///
/// The `--` is not decoration: without it a path that is also a valid
/// revision name (a file called `main`, say) makes git answer about the
/// branch instead of about the file, and the date would be wrong without
/// anything failing.
///
/// # Errors
///
/// Nothing to say, like `committed`: a file the commit does not have, a
/// repository with no commit yet, and a git that could not be asked all
/// mean the same thing here, which is *this side has no date*.
#[note("commands-committed-at")]
pub fn committed_at(root: &Path, path: &str) -> Option<u64> {
    let said = git_out(root, &["log", "-1", "--format=%ct", "--", path]).ok()?;
    said.trim().parse().ok()
}

/// **Sends the branch to its upstream.**
///
/// # It must never wait for a password
///
/// A push that needs a credential and finds no terminal will sit there
/// waiting for one, and the task that runs it is a thread of the IDE: the
/// panel would hang with no way to say why. `GIT_TERMINAL_PROMPT=0` makes
/// git fail instead, with its own sentence, which the panel can show.
///
/// The person's credential HELPER still works -- that is the point of
/// running their git. What is refused is the prompt nobody can answer.
///
/// `--porcelain` so the answer is a line per ref in a shape made for
/// reading, rather than the progress text git writes for a human.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it: no upstream,
/// no credential, the remote refused, or nothing to push.
#[note("commands-push")]
pub fn push(root: &Path) -> Result<String, String> {
    git_quiet(root, &["push", "--porcelain"])
}

/// **Brings the upstream in, without a merge commit of its own.**
///
/// `--rebase`, and not a plain pull: a merge commit for every pull is the
/// history nobody asked for, and the panel has no place to show a merge
/// message. A conflict stops the rebase and the panel's merge list fills
/// up, which is the state it already knows how to show.
///
/// # Errors
///
/// A phrase for the status bar, with git's own words in it -- including the
/// one that says the rebase stopped on a conflict.
#[note("commands-pull")]
pub fn pull(root: &Path) -> Result<String, String> {
    git_quiet(root, &["pull", "--rebase"])
}

/// **The commits behind the checked-out branch**, newest first.
///
/// `limit` is what the panel can draw. There is no way to ask git for "all
/// of it" here and a reason: a repository with a hundred thousand commits
/// would have every one of them read, parsed and allocated so a list of
/// twelve rows could throw the rest away.
///
/// The shape of the answer is [`crate::log::FORMAT`], read by
/// [`crate::log::parse`]. `-z` ends each record with a NUL so that a subject
/// with a newline in it -- which `%s` cannot produce, but a future `%B`
/// could -- still ends where git says it ends.
///
/// **An unborn repository answers an EMPTY LIST, not an error.** `git log`
/// there fails with *your current branch 'main' does not have any commits
/// yet*, and that is not a failure the panel should put in the status bar:
/// the branch exists, nothing has been committed to it, and an empty history
/// is the honest picture. The same decision as [`branches`].
///
/// # Errors
///
/// A phrase for the status bar, when git could not be run or refused for
/// any other reason -- a broken repository, or a `root` that is not one.
#[note("commands-history")]
pub fn history(root: &Path, limit: usize) -> Result<Vec<crate::log::Commit>, String> {
    log(root, limit, crate::log::FORMAT).map(|said| crate::log::parse(&said))
}

/// **The same commits as [`history`], with their parents**: what the graph
/// draws its lanes from.
///
/// # Errors
///
/// As [`history`].
pub fn history_parents(root: &Path, limit: usize) -> Result<Vec<crate::graph::Node>, String> {
    log(root, limit, crate::log::PARENTS_FORMAT).map(|said| crate::log::parse_parents(&said))
}

/// `git log` in `--date-order`, which never lists a parent before all of
/// its children -- what a graph needs, and the list reads the same order.
fn log(root: &Path, limit: usize, format: &str) -> Result<String, String> {
    let count = format!("-{limit}");
    let format = format!("--format={format}");
    match git_out(root, &["log", "-z", "--date-order", &count, &format]) {
        Ok(said) => Ok(said),
        Err(why) if unborn(&why) => Ok(String::new()),
        Err(why) => Err(why),
    }
}

/// Whether git's refusal is the one that means "nothing committed yet".
///
/// Read from the sentence and not from an exit code, because git exits 128
/// for this and for a dozen real failures. The two phrases are git's own,
/// across the versions this has been measured on.
#[note("commands-unborn")]
fn unborn(why: &str) -> bool {
    why.contains("does not have any commits yet") || why.contains("bad default revision")
}

/// Runs git with no way to ask a human anything.
///
/// Every command here runs on a thread of the IDE. One that waits for an
/// answer waits for ever.
fn git_quiet(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = crawrad_os::process::no_console("git");
    command
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        // `ssh` asks on its own terminal, which `GIT_TERMINAL_PROMPT` does
        // not reach: this is the same refusal for a key with a passphrase.
        .env("GIT_SSH_COMMAND", "ssh -oBatchMode=yes");
    let outcome =
        crawrad_os::process::wait(&mut command).map_err(|e| format!("git could not run: {e}"))?;
    if outcome.success {
        let said = outcome.merged();
        return Ok(said.trim().to_string());
    }
    Err(said(&outcome, args))
}

/// The subject line of the last commit, for the panel to show.
///
/// # Errors
///
/// A phrase for the status bar; a repository before its first commit has
/// no last commit, and that is one of them.
#[note("commands-blame")]
pub fn blame(root: &Path, path: &str) -> Result<crate::blame::Blame, String> {
    let said = git_out(root, &["blame", "--porcelain", "--", path])?;
    Ok(crate::blame::Blame::parse(&said))
}

#[note("commands-last-commit")]
pub fn last_commit(root: &Path) -> Result<String, String> {
    git_out(root, &["log", "-1", "--format=%s"]).map(|s| s.trim().to_string())
}

/// **The branches of this repository**, as git orders them.
///
/// `for-each-ref` and not `branch`: `git branch` writes for a person -- a
/// `*` beside the current one, columns, and colour when it thinks it is
/// talking to a terminal -- and a parser of that is a parser of a display.
/// This asks for the names alone, which is what a menu needs.
///
/// Local heads only. A remote-tracking branch is not something to check out
/// by name; what to do with one is a brick of its own.
///
/// # Errors
///
/// A phrase for the status bar. A repository before its first commit has no
/// head at all, and the answer there is an EMPTY list rather than an error:
/// the branch exists, it is just unborn, and the panel already says so.
#[note("commands-branches")]
pub fn branches(root: &Path) -> Result<Vec<String>, String> {
    let said = git_out(
        root,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?;
    Ok(said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

/// **Moves to another branch.**
///
/// `switch` and not `checkout`, and the reason is measured. When the name is
/// a real branch the two agree -- git prefers the ref, even with a file of
/// that same name beside it. They part company when the name is NOT a
/// branch: `git checkout <name>` then reads it as a path and restores that
/// file from the index, throwing the person's changes to it away and
/// exiting 0 -- `Updated 1 path from the index`, which no panel would show
/// as a failure. `git switch <name>` answers `fatal: invalid reference` and
/// touches nothing.
///
/// A branch name that is not there is the ordinary case, not the exotic one:
/// a typo, or a name the panel read before someone else deleted the branch.
///
/// # Errors
///
/// git's own words. The refusal that matters is the one about work that
/// would be lost, and it has to reach the person unedited: only they can
/// decide what to do with their changes.
#[note("commands-switch-to")]
pub fn switch_to(root: &Path, branch: &str) -> Result<String, String> {
    git_quiet(root, &["switch", branch])
}

/// **The remotes this repository knows**, in git's order.
///
/// # Errors
///
/// A phrase for the status bar. An empty list is not an error: a repository
/// with no remote is a working repository, and the answer the panel needs.
#[note("commands-remotes")]
pub fn remotes(root: &Path) -> Result<Vec<String>, String> {
    let said = git_out(root, &["remote"])?;
    Ok(said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

/// **Publishes a branch the remote has never seen.**
///
/// And sets it to follow the copy it creates there.
///
/// `--set-upstream`, which is what makes this different from [`push`]. A
/// branch started here has no upstream, and a plain `git push` then fails
/// with `fatal: The current branch <name> has no upstream branch` and exits
/// **128** -- telling the person to go and type git somewhere else, which is
/// the one thing an IDE exists to spare them. Measured, in a real
/// repository, in `src/test/commands/test.rs`.
///
/// # Errors
///
/// git's own words: the remote refused, the credential was missing, or a
/// branch of that name is already there with other commits on it.
#[note("commands-publish")]
pub fn publish(root: &Path, remote: &str, branch: &str) -> Result<String, String> {
    git_quiet(
        root,
        &["push", "--porcelain", "--set-upstream", remote, branch],
    )
}

/// **Starts a branch here, and moves to it.**
///
/// # Errors
///
/// git's own words: a name already taken, a name git will not accept, or a
/// repository with no commit to branch from.
#[note("commands-switch-new")]
pub fn switch_new(root: &Path, branch: &str) -> Result<String, String> {
    git_quiet(root, &["switch", "--create", branch])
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
