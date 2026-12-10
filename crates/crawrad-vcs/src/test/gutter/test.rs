//! The calha's marks: measured against what the diff really produces, not
//! against what a reading of it suggests.

use super::{Change, Diff};

#[test]
fn a_file_that_matches_its_commit_has_nothing_to_paint() {
    let diff = Diff::between("one\ntwo\nthree\n", "one\ntwo\nthree\n");

    assert!(diff.is_clean());
    assert_eq!(diff.hunks(), &[]);
    assert_eq!(diff.change_at(1), None);
    assert_eq!(diff.change_at(2), None);
}

#[test]
fn inserted_lines_are_added_on_the_lines_they_occupy() {
    let diff = Diff::between("one\nfour\n", "one\ntwo\nthree\nfour\n");

    assert_eq!(diff.hunks().len(), 1);
    let hunk = diff.hunks()[0];
    assert_eq!(hunk.change, Change::Added);
    assert_eq!((hunk.start, hunk.lines), (2, 2));
    assert_eq!(hunk.committed_lines, 0);

    assert_eq!(diff.change_at(1), None);
    assert_eq!(diff.change_at(2), Some(Change::Added));
    assert_eq!(diff.change_at(3), Some(Change::Added));
    assert_eq!(diff.change_at(4), None);
}

#[test]
fn a_rewritten_line_is_one_change_and_not_a_removal_plus_an_addition() {
    // The calha has ONE row for that line. Reporting a removal and an addition
    // would ask it to paint two things in one place, and the person edited one
    // line.
    let diff = Diff::between("one\ntwo\nthree\n", "one\nTWO\nthree\n");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Changed);
    assert_eq!((diff.hunks()[0].start, diff.hunks()[0].lines), (2, 1));
    assert_eq!(diff.hunks()[0].committed_lines, 1);
    assert_eq!(diff.change_at(2), Some(Change::Changed));
}

#[test]
fn removed_lines_cover_no_line_and_are_reported_in_the_gap_above() {
    let diff = Diff::between("one\ntwo\nthree\nfour\n", "one\nfour\n");

    assert_eq!(diff.hunks().len(), 1);
    let hunk = diff.hunks()[0];
    assert_eq!(hunk.change, Change::Removed);
    assert_eq!(hunk.lines, 0, "a removal covers no working line");
    assert_eq!(hunk.committed_lines, 2);
    assert_eq!(hunk.start, 2, "line 2 now sits where the removed text was");

    // Nothing is painted ON a line: the editor would be colouring `four`.
    assert_eq!(diff.change_at(1), None);
    assert_eq!(diff.change_at(2), None);
    assert!(!hunk.covers(2));

    assert_eq!(diff.removed_above(2), 2);
    assert_eq!(diff.removed_above(1), 0);
}

#[test]
fn a_removal_at_the_end_of_the_file_reports_one_past_the_last_line() {
    // The only gap with no line below it. A caller that only ever looks at
    // lines it is drawing would never ask, and the mark would vanish.
    let diff = Diff::between("one\ntwo\nthree\n", "one\n");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Removed);
    assert_eq!(diff.hunks()[0].start, 2);
    assert_eq!(diff.removed_above(2), 2);
}

#[test]
fn a_file_checked_out_with_crlf_is_not_a_file_where_every_line_changed() {
    // `git show` writes what the commit holds; the buffer holds what
    // `core.autocrlf` produced. Comparing the endings paints the whole file.
    let diff = Diff::between("one\ntwo\nthree\n", "one\r\ntwo\r\nthree\r\n");

    assert!(diff.is_clean(), "{:?}", diff.hunks());
}

#[test]
fn a_missing_newline_at_the_end_does_not_light_up_the_last_line() {
    // git reports it, and it is a real difference — but it is not a line of
    // text, and the calha marks lines of text.
    let diff = Diff::between("one\ntwo\n", "one\ntwo");

    assert!(diff.is_clean(), "{:?}", diff.hunks());
}

#[test]
fn a_file_the_commit_does_not_have_is_added_whole() {
    let diff = Diff::between("", "one\ntwo\n");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Added);
    assert_eq!((diff.hunks()[0].start, diff.hunks()[0].lines), (1, 2));
    assert_eq!(diff.change_at(2), Some(Change::Added));
}

#[test]
fn a_file_emptied_to_nothing_is_removed_whole_above_its_first_line() {
    let diff = Diff::between("one\ntwo\n", "");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Removed);
    assert_eq!(diff.hunks()[0].start, 1);
    assert_eq!(diff.removed_above(1), 2);
    assert_eq!(diff.change_at(1), None);
}

#[test]
fn several_edits_in_one_file_come_out_as_several_hunks_in_line_order() {
    let committed = "a\nb\nc\nd\ne\nf\ng\nh\n";
    let working = "a\nB\nc\nd\ne\nf\nextra\ng\nh\n";
    let diff = Diff::between(committed, working);

    let kinds: Vec<Change> = diff.hunks().iter().map(|hunk| hunk.change).collect();
    assert_eq!(kinds, vec![Change::Changed, Change::Added]);

    let starts: Vec<usize> = diff.hunks().iter().map(|hunk| hunk.start).collect();
    assert_eq!(starts, vec![2, 7]);
    assert!(
        starts.windows(2).all(|pair| pair[0] < pair[1]),
        "the hunks must come in line order: {starts:?}"
    );
}

#[test]
fn change_at_never_answers_removed_however_the_file_was_cut() {
    // A caller painting a row asks `change_at`. If it could answer `Removed`
    // the row would be coloured for text that is not on it.
    for (committed, working) in [
        ("a\nb\nc\n", "a\nc\n"),
        ("a\nb\nc\n", "a\n"),
        ("a\nb\nc\n", ""),
        ("a\nb\nc\nd\n", "a\nd\n"),
    ] {
        let diff = Diff::between(committed, working);
        for line in 1..=5 {
            assert_ne!(
                diff.change_at(line),
                Some(Change::Removed),
                "{committed:?} -> {working:?} at line {line}"
            );
        }
    }
}

#[test]
fn a_hunk_covers_its_own_lines_and_not_the_line_after_it() {
    let diff = Diff::between("a\nd\n", "a\nb\nc\nd\n");
    let hunk = diff.hunks()[0];

    assert!(!hunk.covers(1));
    assert!(hunk.covers(2));
    assert!(hunk.covers(3));
    assert!(!hunk.covers(4), "the line after the hunk is not in it");
}

// --- end to end, against the person's own git ------------------------------

use std::path::{Path, PathBuf};

use super::against_commit;

/// A repository of its own for each test, built with the person's git.
fn repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-gutter-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");
    git(&dir, &["init", "-q", "--initial-branch=main", "."]);
    git(&dir, &["config", "user.email", "nobody@example.invalid"]);
    git(&dir, &["config", "user.name", "Nobody"]);
    // Hooks and signing of the machine running the tests must not reach in.
    git(&dir, &["config", "commit.gpgsign", "false"]);
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).current_dir(dir);
    let out = crawrad_os::process::wait(&mut command).expect("git runs");
    assert!(out.success, "git {args:?}: {}", out.merged());
}

#[test]
fn the_buffer_is_compared_with_what_the_commit_really_holds() {
    let dir = repo("committed");
    std::fs::write(dir.join("a.rs"), "one\ntwo\nthree\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "first"]);

    // The buffer, NOT the file on disk: nothing was saved.
    let diff = against_commit(&dir, "a.rs", "one\nTWO\nthree\n");

    assert_eq!(diff.hunks().len(), 1, "{:?}", diff.hunks());
    assert_eq!(diff.change_at(2), Some(Change::Changed));
    assert_eq!(diff.change_at(1), None);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_the_commit_never_had_is_an_addition_from_its_first_line() {
    let dir = repo("untracked");
    std::fs::write(dir.join("seed.rs"), "seed\n").expect("the file");
    git(&dir, &["add", "seed.rs"]);
    git(&dir, &["commit", "-q", "-m", "first"]);

    let diff = against_commit(&dir, "new.rs", "one\ntwo\n");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Added);
    assert_eq!((diff.hunks()[0].start, diff.hunks()[0].lines), (1, 2));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_repository_with_no_commit_yet_shows_the_file_as_added_and_does_not_fail() {
    // `git show HEAD:a.rs` has no HEAD to show. The baseline is empty, which
    // is the truth: nothing is committed.
    let dir = repo("unborn");
    std::fs::write(dir.join("a.rs"), "one\n").expect("the file");

    let diff = against_commit(&dir, "a.rs", "one\ntwo\n");

    assert_eq!(diff.hunks().len(), 1);
    assert_eq!(diff.hunks()[0].change, Change::Added);
    assert_eq!(diff.hunks()[0].lines, 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_committed_with_crlf_does_not_light_up_every_line() {
    // `git show` gives back what the commit holds and what `core.autocrlf`
    // does to it; the `discard` test in `src/test/commands/test.rs` had to
    // normalise for exactly this. A gutter that marked all 3 lines here would
    // be useless on every Windows checkout.
    let dir = repo("crlf");
    std::fs::write(dir.join("a.rs"), "one\r\ntwo\r\nthree\r\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "first"]);

    let diff = against_commit(&dir, "a.rs", "one\ntwo\nthree\n");

    assert!(diff.is_clean(), "{:?}", diff.hunks());

    let _ = std::fs::remove_dir_all(&dir);
}
