use std::path::{Path, PathBuf};

use super::{
    branches, commit, committed, committed_at, discard, history, last_commit, publish, pull, push,
    remotes, remove_untracked, stage, switch_new, switch_to, unstage,
};
use crate::status::{State, read};

/// A repository of its own for each test, built with the person's git.
fn repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-vcs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");
    run(&dir, &["init", "-q", "--initial-branch=main", "."]);
    run(&dir, &["config", "user.email", "nobody@example.invalid"]);
    run(&dir, &["config", "user.name", "Nobody"]);
    // Hooks and signing of the machine running the tests must not reach in.
    run(&dir, &["config", "commit.gpgsign", "false"]);
    dir
}

fn run(dir: &Path, args: &[&str]) {
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).current_dir(dir);
    let out = crawrad_os::process::wait(&mut command).expect("git runs");
    assert!(out.success, "git {args:?}: {}", out.merged());
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).expect("the file");
}

/// Commits with git itself, at a date of our choosing.
fn commit_at(dir: &Path, message: &str, when: u64) {
    let date = format!("@{when} +0000");
    let mut command = crawrad_os::process::no_console("git");
    command
        .args(["commit", "-q", "-m", message])
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .current_dir(dir);
    let out = crawrad_os::process::wait(&mut command).expect("git runs");
    assert!(out.success, "git commit: {}", out.merged());
}

fn state_of(dir: &Path, name: &str) -> (State, State) {
    let status = read(dir).expect("git reads the repository");
    status
        .changes
        .iter()
        .find(|c| c.path == name)
        .map(|c| (c.index, c.worktree))
        .unwrap_or((State::Unchanged, State::Unchanged))
}

#[test]
fn a_file_is_staged_then_unstaged_and_the_file_itself_is_untouched() {
    let dir = repo("stage");
    write(&dir, "kept.rs", "fn main() {}\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    assert_eq!(state_of(&dir, "kept.rs").0, State::Added);

    unstage(&dir, &["kept.rs".to_string()]).expect("unstaged");
    // Back to untracked, and still on disk: unstaging is not discarding.
    assert_eq!(state_of(&dir, "kept.rs").0, State::Untracked);
    assert_eq!(
        std::fs::read_to_string(dir.join("kept.rs")).expect("still there"),
        "fn main() {}\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_deletion_is_staged_too() {
    // `git add` of a file that is gone is only a staged deletion with
    // `--all`; without it, older git answers `did not match any files`.
    let dir = repo("delete");
    write(&dir, "going.rs", "fn main() {}\n");
    stage(&dir, &["going.rs".to_string()]).expect("staged");
    commit(&dir, "first").expect("committed");
    std::fs::remove_file(dir.join("going.rs")).expect("removed");
    stage(&dir, &["going.rs".to_string()]).expect("the deletion is staged");
    assert_eq!(state_of(&dir, "going.rs").0, State::Deleted);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_commit_carries_a_message_of_several_lines_with_quotes_in_it() {
    let dir = repo("commit");
    write(&dir, "a.rs", "fn main() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    // The shape that breaks a `-m`: newlines, a quote, a backtick and a
    // character outside ASCII.
    let message = "fix(ide): the Run card says \"Installing\"\n\nAnd a `backtick`, plus an em dash \u{2014} and acentuação.";
    commit(&dir, message).expect("committed");

    let subject = last_commit(&dir).expect("the last commit");
    assert_eq!(subject, "fix(ide): the Run card says \"Installing\"");
    let status = read(&dir).expect("git reads it");
    assert!(!status.dirty(), "{:#?}", status.changes);

    // And the message file does not stay behind: the next commit would
    // silently reuse it.
    assert!(!dir.join(".git").join("CRAWRAD_COMMITMSG").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_empty_message_is_refused_before_git_is_asked() {
    let dir = repo("empty-msg");
    write(&dir, "a.rs", "fn main() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    let refusal = commit(&dir, "   \n  ").expect_err("refused");
    assert_eq!(refusal, "a commit needs a message");
    // Nothing happened: the file is still staged, waiting for a message.
    assert_eq!(state_of(&dir, "a.rs").0, State::Added);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_commit_with_nothing_staged_fails_with_gits_own_words() {
    let dir = repo("nothing");
    write(&dir, "a.rs", "fn main() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    commit(&dir, "first").expect("committed");
    // Nothing staged now.
    let refusal = commit(&dir, "again").expect_err("refused");
    assert!(
        refusal.to_lowercase().contains("nothing") || refusal.to_lowercase().contains("no changes"),
        "git's own refusal should be shown, not ours: {refusal}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn discard_throws_the_change_away_and_leaves_the_committed_file() {
    let dir = repo("discard");
    write(&dir, "a.rs", "fn main() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    commit(&dir, "first").expect("committed");
    write(&dir, "a.rs", "fn main() { broken\n");
    assert_eq!(state_of(&dir, "a.rs").1, State::Modified);

    discard(&dir, &["a.rs".to_string()]).expect("discarded");
    // Compared without the line endings: git checks the file out with the
    // endings the person's `core.autocrlf` asks for, so on Windows the
    // newline written above comes back as a carriage return and a newline.
    // What is under test is the CONTENT returning, not whose newline won.
    let back = std::fs::read_to_string(dir.join("a.rs")).expect("the file is back");
    assert_eq!(back.replace("\r\n", "\n"), "fn main() {}\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_whose_name_looks_like_a_flag_is_still_a_file() {
    // `--hard` as a file name is why every one of these passes paths after
    // `--`. Without it git reads the person's own file as a flag.
    let dir = repo("flagname");
    write(&dir, "--hard", "not a flag\n");
    stage(&dir, &["--hard".to_string()]).expect("staged");
    assert_eq!(state_of(&dir, "--hard").0, State::Added);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn asking_for_nothing_is_not_a_failure() {
    let dir = repo("nopaths");
    assert_eq!(stage(&dir, &[]), Ok(()));
    assert_eq!(unstage(&dir, &[]), Ok(()));
    assert_eq!(discard(&dir, &[]), Ok(()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn discard_refuses_the_whole_call_when_one_path_is_untracked() {
    // Measured, and it is why the panel splits the list: `restore` works
    // from the index, an untracked file is in no index, and git answers
    // `did not match any file(s) known to git` -- having restored NOTHING,
    // not even the tracked file named beside it.
    let dir = repo("discard-mixed");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "kept.rs", "one\ntwo\n");
    write(&dir, "fresh.rs", "new\n");

    let why = discard(&dir, &["kept.rs".to_string(), "fresh.rs".to_string()])
        .expect_err("git refuses the pathspec");
    assert!(why.contains("fresh.rs"), "git said: {why}");
    assert_eq!(
        std::fs::read_to_string(dir.join("kept.rs")).expect("still there"),
        "one\ntwo\n",
        "the tracked file was not restored either"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn remove_untracked_deletes_the_new_file_and_leaves_the_rest() {
    let dir = repo("clean");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "fresh.rs", "new\n");
    assert_eq!(state_of(&dir, "fresh.rs").1, State::Untracked);

    remove_untracked(&dir, &["fresh.rs".to_string()]).expect("removed");

    assert!(!dir.join("fresh.rs").exists(), "the new file is gone");
    assert!(
        dir.join("kept.rs").exists(),
        "the committed file is untouched"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn remove_untracked_leaves_a_tracked_file_alone() {
    // `clean` only ever touches what git does not track, and this is what
    // makes the panel's split safe in the other direction too.
    let dir = repo("clean-tracked");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "kept.rs", "one\ntwo\n");

    remove_untracked(&dir, &["kept.rs".to_string()]).expect("git says nothing to do");

    assert_eq!(
        std::fs::read_to_string(dir.join("kept.rs")).expect("still there"),
        "one\ntwo\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn committed_gives_the_file_as_the_last_commit_has_it() {
    let dir = repo("committed");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "kept.rs", "one\ntwo\n");

    let base = committed(&dir, "kept.rs").expect("the commit has it");

    assert_eq!(base.replace("\r\n", "\n"), "one\n");
    assert_eq!(
        std::fs::read_to_string(dir.join("kept.rs")).expect("on disk"),
        "one\ntwo\n",
        "it reads the commit, never the disk"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn committed_reads_the_commit_and_not_the_index() {
    // A bar that vanished the moment a change was staged would be saying
    // "this is committed" about something that is not.
    let dir = repo("committed-index");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "kept.rs", "one\ntwo\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged again");

    let base = committed(&dir, "kept.rs").expect("the commit still has it");

    assert_eq!(base.replace("\r\n", "\n"), "one\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn committed_at_gives_the_time_of_the_commit_that_touched_the_file() {
    let dir = repo("committed-at");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    let at = committed_at(&dir, "kept.rs").expect("the commit has a date");

    // The clock, not a parse of some other field: the commit was just made,
    // so its time is within a minute of now, and it is in SECONDS -- a
    // milliseconds answer would be a thousand times too big and would show
    // as a date in the year 56000.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs();
    assert!(
        at <= now && now - at < 60,
        "committed_at {at} against now {now}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn committed_at_answers_about_the_file_and_not_about_a_branch_of_the_same_name() {
    // Without the `--`, git reads `main` as the branch and dates the TIP of
    // it -- an answer that is wrong without anything having failed. The two
    // commits are given dates of our own, because two commits made in the
    // same second cannot tell the two answers apart.
    const OLD: u64 = 1_000_000_000;
    const NEW: u64 = 1_700_000_000;
    let dir = repo("committed-at-ambiguous");
    // A file named exactly like the branch, in the OLDER commit.
    write(&dir, "main", "a file called main\n");
    stage(&dir, &["main".to_string()]).expect("staged");
    commit_at(&dir, "the file called main", OLD);
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit_at(&dir, "the later commit", NEW);

    // The file's own commit, which is not the tip the branch name points at.
    assert_eq!(committed_at(&dir, "main"), Some(OLD));
    assert_eq!(committed_at(&dir, "kept.rs"), Some(NEW));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_untracked_file_and_a_repository_with_no_commit_have_no_baseline() {
    let dir = repo("committed-none");
    write(&dir, "fresh.rs", "new\n");

    // No commit at all yet: `HEAD` resolves to nothing.
    assert_eq!(committed(&dir, "fresh.rs"), None);

    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    // There is a commit now, but this file is not in it.
    assert_eq!(committed(&dir, "fresh.rs"), None);
    assert_eq!(committed(&dir, "never/heard/of.rs"), None);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// Push and pull, against a REAL remote
// ---------------------------------------------------------------------------

/// A bare repository beside the working one, and a branch that tracks it.
///
/// A real remote, on this disk: no network, no credentials, and still the
/// same `git push` the person would type.
fn with_remote(name: &str) -> (PathBuf, PathBuf) {
    let dir = repo(name);
    let bare = std::env::temp_dir().join(format!("crawrad-vcs-{name}-bare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&bare);
    std::fs::create_dir_all(&bare).expect("the bare folder");
    run(
        &bare,
        &["init", "-q", "--bare", "--initial-branch=main", "."],
    );

    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    run(
        &dir,
        &["remote", "add", "origin", &bare.display().to_string()],
    );
    run(&dir, &["push", "-u", "origin", "main"]);
    (dir, bare)
}

#[test]
fn push_sends_what_the_branch_has_and_says_so() {
    let (dir, bare) = with_remote("push");
    write(&dir, "kept.rs", "one\ntwo\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the second commit").expect("committed");

    let said = push(&dir).expect("pushed");
    assert!(said.contains("main"), "git said: {said}");

    // The remote really moved: its HEAD is the commit we just made.
    let theirs = crawrad_os::process::no_console("git")
        .args(["log", "-1", "--format=%s"])
        .current_dir(&bare)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&theirs.stdout).trim(),
        "the second commit"
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn push_with_nothing_to_send_is_not_a_failure() {
    let (dir, bare) = with_remote("push-nothing");

    push(&dir).expect("everything is already there");

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn pull_brings_the_other_side_in() {
    let (dir, bare) = with_remote("pull");
    // Somebody else pushes: a second clone is the only honest way to make
    // a commit arrive from outside.
    let other = std::env::temp_dir().join(format!("crawrad-vcs-pull-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&other);
    run(
        &std::env::temp_dir(),
        &[
            "clone",
            "-q",
            &bare.display().to_string(),
            &other.display().to_string(),
        ],
    );
    run(&other, &["config", "user.email", "nobody@example.invalid"]);
    run(&other, &["config", "user.name", "Nobody"]);
    write(&other, "theirs.rs", "from the other side\n");
    run(&other, &["add", "--all", "--"]);
    run(&other, &["commit", "-q", "-m", "a commit from elsewhere"]);
    run(&other, &["push", "-q"]);

    pull(&dir).expect("pulled");

    assert!(
        dir.join("theirs.rs").exists(),
        "the other side's file did not arrive"
    );
    assert_eq!(
        last_commit(&dir).expect("there is a commit"),
        "a commit from elsewhere"
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bare);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn a_push_with_no_upstream_refuses_with_gits_own_words() {
    let dir = repo("push-no-upstream");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    let why = push(&dir).expect_err("there is nowhere to push to");
    // git's own sentence, measured and not guessed: it says `No configured
    // push destination.`, not a word about upstreams.
    assert!(
        why.contains("push destination"),
        "git said something else: {why}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_push_that_would_need_a_password_fails_instead_of_waiting() {
    // The whole reason `GIT_TERMINAL_PROMPT=0` is set: this runs on a thread
    // of the IDE, and a command that waits for an answer waits for ever.
    // The remote here needs a credential and there is no terminal to ask on.
    let dir = repo("push-no-prompt");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    run(
        &dir,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/nobody/nothing.git",
        ],
    );
    run(&dir, &["config", "credential.helper", ""]);
    // No `--set-upstream-to`: there is no `origin/main` to point at until
    // something has been fetched, and git refuses to invent one. Pushing
    // the branch by name reaches the remote just the same, which is all
    // this test needs it to do.

    let started = std::time::Instant::now();
    let why = super::git_quiet(&dir, &["push", "--porcelain", "origin", "main"])
        .expect_err("there is no credential and no terminal");

    assert!(
        started.elapsed() < std::time::Duration::from_secs(60),
        "the push hung instead of refusing: {why}"
    );
    assert!(!why.is_empty(), "it refused without saying anything");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_branches_are_the_local_heads_by_name_with_no_display_in_them() {
    let dir = repo("branches");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    assert_eq!(branches(&dir), Ok(vec!["main".to_string()]));

    switch_new(&dir, "feat/a-branch").expect("made and moved to");
    let all = branches(&dir).expect("read");

    // The names alone: no `*` beside the current one, no colour, no columns.
    assert_eq!(all, vec!["feat/a-branch".to_string(), "main".to_string()]);
    assert!(all.iter().all(|name| !name.contains('*')));
    assert_eq!(
        read(&dir).expect("status").branch.as_deref(),
        Some("feat/a-branch")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_repository_before_its_first_commit_has_no_branch_to_list_and_that_is_not_an_error() {
    let dir = repo("branches-unborn");
    write(&dir, "fresh.rs", "new\n");

    assert_eq!(branches(&dir), Ok(Vec::new()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_that_is_not_a_branch_is_refused_and_a_file_of_that_name_is_untouched() {
    // Measured, and the whole reason this calls `switch`: `git checkout
    // <name>` on a name that is NOT a branch reads it as a path, restores
    // that file from the index -- throwing the person's work away -- and
    // exits 0 saying `Updated 1 path from the index`. A panel cannot show
    // that as the failure it is.
    let dir = repo("switch-not-a-branch");
    write(&dir, "notabranch", "committed\n");
    stage(&dir, &["notabranch".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    write(&dir, "notabranch", "my work\n");

    let why = switch_to(&dir, "notabranch").expect_err("there is no such branch");

    assert!(!why.is_empty(), "a sentence for the status bar: {why}");
    assert_eq!(
        std::fs::read_to_string(dir.join("notabranch")).expect("on disk"),
        "my work\n",
        "the work is still there: nothing was restored over it"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn switching_to_a_real_branch_carries_the_work_over() {
    let dir = repo("switch-real");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");
    switch_new(&dir, "other").expect("made and moved to");
    write(&dir, "kept.rs", "changed here\n");

    switch_to(&dir, "main").expect("moved to the branch");

    assert_eq!(read(&dir).expect("status").branch.as_deref(), Some("main"));
    assert_eq!(
        std::fs::read_to_string(dir.join("kept.rs")).expect("on disk"),
        "changed here\n",
        "the change is carried over, not thrown away"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_branch_that_cannot_be_made_says_git_own_words() {
    let dir = repo("switch-refused");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    let why = switch_new(&dir, "main").expect_err("the name is taken");
    assert!(
        why.to_lowercase().contains("main"),
        "git's own words, naming it: {why}"
    );
    let why = switch_to(&dir, "never-heard-of").expect_err("no such branch");
    assert!(!why.is_empty(), "a sentence for the status bar");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------

#[test]
fn the_remotes_are_the_names_alone_and_none_is_not_a_failure() {
    let dir = repo("remotes");
    write(&dir, "kept.rs", "one\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "the first commit").expect("committed");

    // A repository with no remote is a working repository, not an error: it
    // is what `git init` leaves behind, and the panel has to be able to say
    // so instead of handing over git's `No configured push destination`.
    assert_eq!(remotes(&dir).expect("git answers"), Vec::<String>::new());

    run(
        &dir,
        &["remote", "add", "origin", "https://a.invalid/x.git"],
    );
    run(
        &dir,
        &["remote", "add", "second", "https://b.invalid/y.git"],
    );

    // The names alone, in git's order, with no URL and no decoration: `-v`
    // would give two lines per remote, which is a display to parse.
    assert_eq!(
        remotes(&dir).expect("git answers"),
        vec!["origin".to_string(), "second".to_string()]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_branch_started_here_has_no_upstream_and_a_plain_push_refuses() {
    // The defect this measures: the IDE lets a person start a branch, and
    // then could not publish it. A repository made by CLONING proves nothing
    // here -- the clone writes the tracking configuration itself -- so the
    // branch has to be born with `switch --create`, as the panel does it.
    let (dir, bare) = with_remote("publish");
    switch_new(&dir, "feature").expect("the branch starts");
    write(&dir, "kept.rs", "one\ntwo\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "a commit on the new branch").expect("committed");

    // git refuses, and its advice is to go and type git somewhere else.
    let why = push(&dir).expect_err("a branch nobody has seen cannot be pushed");
    assert!(
        why.contains("no upstream branch"),
        "git said something else: {why}"
    );

    // Publishing sends it AND leaves it following the remote copy.
    let said = publish(&dir, "origin", "feature").expect("published");
    assert!(said.contains("feature"), "git said: {said}");
    assert_eq!(
        read(&dir).expect("git reads the repository").upstream,
        Some("origin/feature".to_string()),
        "the branch was sent but left untracked"
    );

    // And from then on the plain push is the right command again.
    write(&dir, "kept.rs", "one\ntwo\nthree\n");
    stage(&dir, &["kept.rs".to_string()]).expect("staged");
    commit(&dir, "a second commit").expect("committed");
    push(&dir).expect("the branch is tracked now");

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn the_history_is_newest_first_with_the_author_and_the_time_git_recorded() {
    let dir = repo("history");
    write(&dir, "a.rs", "fn a() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    commit_at(&dir, "the first thing", 1_700_000_000);
    write(&dir, "b.rs", "fn b() {}\n");
    stage(&dir, &["b.rs".to_string()]).expect("staged");
    commit_at(&dir, "the second thing", 1_700_086_400);

    let read = history(&dir, 12).expect("git reads the history");
    assert_eq!(read.len(), 2);
    // Newest first, which is `git log`'s own order and the order a person
    // reads a history in.
    assert_eq!(read[0].subject, "the second thing");
    assert_eq!(read[1].subject, "the first thing");
    assert_eq!(read[0].when, 1_700_086_400);
    assert_eq!(read[1].when, 1_700_000_000);
    assert_eq!(read[0].author, "Nobody");
    // The short hash is a prefix of the full one git gave, and the full one
    // is what another command would be handed.
    assert!(read[0].hash.starts_with(read[0].short()));
    assert_eq!(read[0].short().len(), 7);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_history_stops_at_the_limit_it_was_given() {
    let dir = repo("history-limit");
    for i in 0..5 {
        write(&dir, "a.rs", &format!("fn a{i}() {{}}\n"));
        stage(&dir, &["a.rs".to_string()]).expect("staged");
        commit_at(&dir, &format!("commit {i}"), 1_700_000_000 + i * 60);
    }
    assert_eq!(history(&dir, 2).expect("read").len(), 2);
    assert_eq!(history(&dir, 2).expect("read")[0].subject, "commit 4");
    assert_eq!(history(&dir, 99).expect("read").len(), 5);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_repository_before_its_first_commit_has_an_empty_history_and_not_an_error() {
    // git exits 128 here with "does not have any commits yet". That is not
    // something to put in the status bar: the branch exists, nothing is on
    // it, and an empty list is the honest picture. Same decision as
    // `branches`.
    let dir = repo("history-unborn");
    assert_eq!(history(&dir, 12), Ok(Vec::new()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_folder_that_is_not_a_repository_is_an_error_and_says_so() {
    let dir = std::env::temp_dir().join(format!("crawrad-vcs-no-repo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");
    let why = history(&dir, 12).expect_err("not a repository");
    assert!(
        why.contains("not a git repository") || why.contains("fatal"),
        "git's own words, and they were: {why}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_subject_and_an_author_full_of_separators_survive_a_real_git() {
    // The fixtures in `src/test/log/` are the shape I believe git writes.
    // This is the same claim asked of the person's own git: a name and a
    // message carrying every printable separator anyone would have reached
    // for come back whole.
    let dir = repo("history-separators");
    run(&dir, &["config", "user.name", "Pinheiro, Isaque | Tecsis"]);
    write(&dir, "a.rs", "fn a() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    commit_at(&dir, "fix(x): a | b, c -- and \"d\"", 1_700_000_000);

    let read = history(&dir, 12).expect("read");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].author, "Pinheiro, Isaque | Tecsis");
    assert_eq!(read[0].subject, "fix(x): a | b, c -- and \"d\"");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_message_of_several_lines_gives_its_first_line_as_the_subject() {
    // `%s` is the subject, so the body never reaches the row. A row that
    // carried the body would be as tall as the commit message.
    let dir = repo("history-body");
    write(&dir, "a.rs", "fn a() {}\n");
    stage(&dir, &["a.rs".to_string()]).expect("staged");
    commit_at(
        &dir,
        "feat(x): the headline\n\nThe body, which has\nseveral lines of its own.\n",
        1_700_000_000,
    );
    let read = history(&dir, 12).expect("read");
    assert_eq!(read[0].subject, "feat(x): the headline");
    let _ = std::fs::remove_dir_all(&dir);
}
