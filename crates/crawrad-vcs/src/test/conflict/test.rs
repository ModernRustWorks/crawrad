//! Both sides of a conflict: read against markers written by hand, and
//! against markers written by a REAL `git merge` in both of its styles.

use std::path::{Path, PathBuf};

use super::{Conflicted, Take};

/// The two-way shape, as `merge.conflictStyle = merge` writes it.
const TWO_WAY: &str = "\
before
<<<<<<< HEAD
mine
=======
yours
>>>>>>> side
after
";

/// The three-way shape, as `diff3` writes it.
const THREE_WAY: &str = "\
before
<<<<<<< HEAD
mine
||||||| d5fa019
was
=======
yours
>>>>>>> side
after
";

#[test]
fn a_file_with_no_markers_comes_back_byte_for_byte() {
    // The invariant everything else rests on: a reader that splits on `\\n`
    // and joins on `\\n` rewrites every line ending in the repository the
    // first time it touches a Windows checkout.
    for text in [
        "plain\nlines\n",
        "crlf\r\nlines\r\n",
        "no trailing newline",
        "",
        "mixed\r\nendings\nin one file\r\n",
    ] {
        let file = Conflicted::parse(text);
        assert!(!file.is_conflicted(), "{text:?}");
        assert_eq!(file.take_all(Take::Ours), text, "{text:?}");
        assert_eq!(file.take_all(Take::Both), text, "{text:?}");
    }
}

#[test]
fn the_two_sides_and_their_labels_are_read() {
    let file = Conflicted::parse(TWO_WAY);

    assert!(file.is_conflicted());
    assert_eq!(file.clashes().len(), 1);
    let clash = file.clashes()[0];
    assert_eq!(clash.ours, "mine\n");
    assert_eq!(clash.theirs, "yours\n");
    assert_eq!(clash.ours_label, "HEAD");
    assert_eq!(clash.theirs_label, "side");
    assert_eq!(clash.base, None, "the default style has no base");
}

#[test]
fn the_three_way_style_also_gives_what_was_there_before() {
    let file = Conflicted::parse(THREE_WAY);

    let clash = file.clashes()[0];
    assert_eq!(clash.ours, "mine\n");
    assert_eq!(clash.theirs, "yours\n");
    assert_eq!(clash.base.as_deref(), Some("was\n"));
}

#[test]
fn an_empty_base_is_a_base_and_not_the_absence_of_one() {
    // `diff3` writes an EMPTY base when both sides ADDED lines where there
    // was nothing. Deciding by "the buffer is empty" reports that file as if
    // the person had the default style, and the panel then offers no
    // "what was here before".
    let text = "<<<<<<< HEAD\nmine\n||||||| abc1234\n=======\nyours\n>>>>>>> side\n";

    let file = Conflicted::parse(text);

    assert_eq!(file.clashes()[0].base.as_deref(), Some(""));
}

#[test]
fn the_three_ways_out_each_give_the_file_they_promise() {
    let file = Conflicted::parse(TWO_WAY);

    assert_eq!(file.take_all(Take::Ours), "before\nmine\nafter\n");
    assert_eq!(file.take_all(Take::Theirs), "before\nyours\nafter\n");
    assert_eq!(file.take_all(Take::Both), "before\nmine\nyours\nafter\n");
}

#[test]
fn settling_one_clash_leaves_the_other_exactly_as_git_wrote_it() {
    // A half-settled file still has to be a file git recognises as
    // conflicted, down to the base section's own label.
    let text = "<<<<<<< HEAD\na\n=======\nb\n>>>>>>> t\nmiddle\n\
                <<<<<<< HEAD\nc\n||||||| 9f8e7d6\nwas\n=======\nd\n>>>>>>> t\n";

    let settled = Conflicted::parse(text).take(0, Take::Ours);

    assert_eq!(
        settled,
        "a\nmiddle\n<<<<<<< HEAD\nc\n||||||| 9f8e7d6\nwas\n=======\nd\n>>>>>>> t\n"
    );
    assert!(
        settled.contains("||||||| 9f8e7d6"),
        "the base label was rebuilt instead of kept"
    );
}

#[test]
fn a_clash_the_file_does_not_have_changes_nothing() {
    // An editor whose button fires twice must not corrupt the file.
    let file = Conflicted::parse(TWO_WAY);

    assert_eq!(file.take(9, Take::Ours), TWO_WAY);
    assert_eq!(file.take(1, Take::Theirs), TWO_WAY);
}

#[test]
fn a_clash_with_no_closing_marker_loses_nothing() {
    // Guessing where it ends risks eating the person's work. Showing them the
    // markers does not.
    let text = "before\n<<<<<<< HEAD\nmine\n=======\nyours\nno closing marker\n";

    let file = Conflicted::parse(text);

    assert!(!file.is_conflicted());
    assert_eq!(file.take_all(Take::Ours), text);
}

#[test]
fn eight_of_the_character_is_not_a_marker_and_neither_is_six() {
    // git's rule is EXACTLY seven, then a space or the end of the line. It
    // matters: a file that talks about conflicts holds such lines, and this
    // test file is one.
    for text in [
        "<<<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side\n",
        "<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side\n",
        "<<<<<<<HEAD\nmine\n=======\nyours\n>>>>>>> side\n",
    ] {
        let file = Conflicted::parse(text);
        assert!(!file.is_conflicted(), "{text:?} was read as a conflict");
        assert_eq!(file.take_all(Take::Ours), text);
    }
}

#[test]
fn a_marker_with_no_label_at_all_is_still_a_marker() {
    // `git checkout --conflict` and some tools write a bare `<<<<<<<`.
    let text = "<<<<<<<\nmine\n=======\nyours\n>>>>>>>\n";

    let file = Conflicted::parse(text);

    assert!(file.is_conflicted());
    assert_eq!(file.clashes()[0].ours_label, "");
    assert_eq!(file.take_all(Take::Theirs), "yours\n");
}

#[test]
fn a_conflicted_crlf_file_is_settled_as_a_crlf_file() {
    let text = "before\r\n<<<<<<< HEAD\r\nmine\r\n=======\r\nyours\r\n>>>>>>> side\r\nafter\r\n";

    let settled = Conflicted::parse(text).take_all(Take::Ours);

    assert_eq!(settled, "before\r\nmine\r\nafter\r\n");
    assert!(!settled.contains("\n\n"), "a line ending was rewritten");
}

#[test]
fn the_clash_says_which_rows_an_editor_must_put_its_buttons_over() {
    let file = Conflicted::parse(TWO_WAY);
    let clash = file.clashes()[0];

    assert_eq!(clash.start, 2, "the `<<<<<<<` is on line 2");
    assert_eq!(clash.lines, 5, "five rows, the markers counted");

    let three = Conflicted::parse(THREE_WAY);
    assert_eq!(three.clashes()[0].start, 2);
    assert_eq!(three.clashes()[0].lines, 7);
}

#[test]
fn a_clash_that_ends_the_file_without_a_newline_still_closes() {
    let text = "<<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side";

    let file = Conflicted::parse(text);

    assert!(file.is_conflicted());
    assert_eq!(file.take_all(Take::Ours), "mine\n");
}

#[test]
fn taking_both_does_not_run_the_two_sides_into_one_line() {
    // The last line of a side may have no ending of its own.
    let text = "<<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side\n";

    assert_eq!(
        Conflicted::parse(text).take_all(Take::Both),
        "mine\nyours\n"
    );
}

// --- against a real `git merge` --------------------------------------------

/// A repository with a merge that does not go through, in the style asked for.
fn conflicted(name: &str, style: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-conflict-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");
    git(&dir, &["init", "-q", "--initial-branch=main", "."]);
    git(&dir, &["config", "user.email", "nobody@example.invalid"]);
    git(&dir, &["config", "user.name", "Nobody"]);
    git(&dir, &["config", "commit.gpgsign", "false"]);
    git(&dir, &["config", "merge.conflictStyle", style]);

    std::fs::write(dir.join("a.txt"), "one\ntwo\nthree\n").expect("the file");
    git(&dir, &["add", "a.txt"]);
    git(&dir, &["commit", "-q", "-m", "base"]);

    git(&dir, &["checkout", "-q", "-b", "side"]);
    std::fs::write(dir.join("a.txt"), "one\nSIDE\nthree\n").expect("the file");
    git(&dir, &["commit", "-q", "-am", "side"]);

    git(&dir, &["checkout", "-q", "main"]);
    std::fs::write(dir.join("a.txt"), "one\nMAIN\nthree\n").expect("the file");
    git(&dir, &["commit", "-q", "-am", "main"]);

    // This one is EXPECTED to fail: that is the whole point.
    let mut command = crawrad_os::process::no_console("git");
    command.args(["merge", "side"]).current_dir(&dir);
    let out = crawrad_os::process::wait(&mut command).expect("git runs");
    assert!(!out.success, "the merge was supposed to conflict");
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let mut command = crawrad_os::process::no_console("git");
    command.args(args).current_dir(dir);
    let out = crawrad_os::process::wait(&mut command).expect("git runs");
    assert!(out.success, "git {args:?}: {}", out.merged());
}

#[test]
fn what_a_real_merge_writes_in_the_default_style_is_read() {
    let dir = conflicted("default", "merge");
    let text = std::fs::read_to_string(dir.join("a.txt")).expect("the conflicted file");

    let file = Conflicted::parse(&text);

    assert!(file.is_conflicted(), "parsed nothing from:\n{text}");
    assert_eq!(file.clashes().len(), 1);
    let clash = file.clashes()[0];
    assert!(clash.ours.contains("MAIN"), "ours was {:?}", clash.ours);
    assert!(
        clash.theirs.contains("SIDE"),
        "theirs was {:?}",
        clash.theirs
    );
    assert_eq!(clash.ours_label, "HEAD");
    assert_eq!(clash.base, None);

    let settled = file.take_all(Take::Ours);
    assert!(!settled.contains("<<<<<<<"), "markers left in:\n{settled}");
    assert!(settled.contains("MAIN") && !settled.contains("SIDE"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_a_real_merge_writes_in_the_diff3_style_is_read_with_its_base() {
    let dir = conflicted("diff3", "diff3");
    let text = std::fs::read_to_string(dir.join("a.txt")).expect("the conflicted file");

    let file = Conflicted::parse(&text);

    assert!(file.is_conflicted(), "parsed nothing from:\n{text}");
    let clash = file.clashes()[0];
    let base = clash.base.as_deref().unwrap_or_else(|| {
        panic!("diff3 wrote no base that this reader found, in:\n{text}");
    });
    assert!(base.contains("two"), "the base was {base:?}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_file_settled_here_is_a_file_git_no_longer_calls_conflicted() {
    // The end of the story: the person presses a button and the merge can be
    // committed. Anything short of that is a model nobody can use.
    let dir = conflicted("settles", "merge");
    let text = std::fs::read_to_string(dir.join("a.txt")).expect("the conflicted file");

    let settled = Conflicted::parse(&text).take_all(Take::Theirs);
    std::fs::write(dir.join("a.txt"), &settled).expect("write the settled file");
    git(&dir, &["add", "a.txt"]);
    git(&dir, &["commit", "-q", "-m", "settled"]);

    let status = crate::status::read(&dir).expect("git reads the repository");
    assert!(
        status.conflicted().is_empty(),
        "git still calls it conflicted: {:?}",
        status.conflicted()
    );

    let back = std::fs::read_to_string(dir.join("a.txt")).expect("read it back");
    assert!(
        back.contains("SIDE"),
        "the chosen side is not there: {back:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
