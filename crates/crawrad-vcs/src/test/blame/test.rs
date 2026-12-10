//! The blame: measured against real `git blame --porcelain` output, including
//! the two shapes that a reading of the format does not reveal.

use std::path::{Path, PathBuf};

use super::Blame;

/// A record with the full header, as git writes it the FIRST time a commit
/// appears.
fn first(hash: &str, line: usize, author: &str, when: u64, summary: &str, text: &str) -> String {
    format!(
        "{hash} {line} {line} 1\n\
         author {author}\n\
         author-mail <nobody@example.invalid>\n\
         author-time {when}\n\
         author-tz +0000\n\
         committer {author}\n\
         committer-time {when}\n\
         summary {summary}\n\
         filename src/lib.rs\n\
         \t{text}\n"
    )
}

/// A record of a commit already seen: the hash and nothing else.
fn again(hash: &str, line: usize, text: &str) -> String {
    format!("{hash} {line} {line}\n\t{text}\n")
}

const ADA: &str = "1111111111111111111111111111111111111111";
const BOB: &str = "2222222222222222222222222222222222222222";
const ZEROES: &str = "0000000000000000000000000000000000000000";

#[test]
fn a_line_names_its_commit_with_the_author_and_the_subject() {
    let text = first(
        ADA,
        1,
        "Ada Lovelace",
        1_700_000_000,
        "the first note",
        "fn main() {}",
    );

    let blame = Blame::parse(&text);

    assert_eq!(blame.lines(), 1);
    assert_eq!(blame.commits(), 1);
    let commit = blame.at(1).expect("line 1 has a commit");
    assert_eq!(commit.hash, ADA);
    assert_eq!(commit.author, "Ada Lovelace");
    assert_eq!(commit.when, 1_700_000_000);
    assert_eq!(commit.subject, "the first note");
    assert_eq!(commit.short(), "1111111");
}

#[test]
fn the_second_line_of_one_commit_carries_no_fields_and_is_not_an_authorless_commit() {
    // The trap the format hides: the header comes ONCE per commit. A parser
    // expecting it on every record reads line 2 as a commit with no author.
    let mut text = first(ADA, 1, "Ada", 1_700_000_000, "one note", "fn main() {}");
    text.push_str(&again(ADA, 2, "    let x = 1;"));
    text.push_str(&again(ADA, 3, "}"));

    let blame = Blame::parse(&text);

    assert_eq!(blame.lines(), 3);
    assert_eq!(blame.commits(), 1, "one commit, not three");
    for line in 1..=3 {
        let commit = blame.at(line).expect("every line has the commit");
        assert_eq!(commit.author, "Ada", "line {line} lost its author");
        assert_eq!(commit.subject, "one note", "line {line} lost its subject");
    }
}

#[test]
fn two_commits_in_one_file_are_each_held_once() {
    let mut text = first(ADA, 1, "Ada", 1_700_000_000, "ada's note", "fn main() {}");
    text.push_str(&first(
        BOB,
        2,
        "Bob",
        1_700_000_500,
        "bob's note",
        "    let x = 1;",
    ));
    text.push_str(&again(ADA, 3, "}"));

    let blame = Blame::parse(&text);

    assert_eq!(blame.commits(), 2);
    assert_eq!(blame.at(1).map(|c| c.author.as_str()), Some("Ada"));
    assert_eq!(blame.at(2).map(|c| c.author.as_str()), Some("Bob"));
    assert_eq!(blame.at(3).map(|c| c.author.as_str()), Some("Ada"));
    assert_eq!(blame.at(3).map(|c| c.hash.as_str()), Some(ADA));
}

#[test]
fn an_uncommitted_line_has_no_commit_and_gits_invented_summary_is_dropped() {
    // git writes `summary Version of src/lib.rs from src/lib.rs` for a line
    // that is not committed. In a column of commit messages that reads as a
    // commit message.
    let text = first(
        ZEROES,
        1,
        "Not Committed Yet",
        1_700_000_000,
        "Version of src/lib.rs from src/lib.rs",
        "fn main() {}",
    );

    let blame = Blame::parse(&text);

    assert_eq!(blame.lines(), 1);
    assert_eq!(blame.commits(), 0, "forty zeroes is not a commit");
    assert!(blame.at(1).is_none());
    assert!(blame.is_uncommitted(1));
    // Not merely unreachable through `at`: the invented text is not HELD, so
    // no accessor added later can surface it.
    assert!(
        !format!("{blame:?}").contains("Version of"),
        "git's invented summary was kept: {blame:?}"
    );
}

#[test]
fn a_line_outside_the_blame_is_unknown_and_not_uncommitted() {
    // Two different answers. A panel that treats unknown as uncommitted
    // labels the whole file "Not Committed Yet".
    let text = first(ADA, 1, "Ada", 1_700_000_000, "one note", "fn main() {}");

    let blame = Blame::parse(&text);

    assert!(blame.at(9).is_none());
    assert!(!blame.is_uncommitted(9));
    assert!(blame.at(0).is_none(), "there is no line zero");
    assert!(!blame.is_uncommitted(0));
}

#[test]
fn a_blame_of_one_line_lands_on_that_line_and_leaves_the_others_unknown() {
    // `git blame -L 24,24` reports final line 24. Counting records instead of
    // reading the number would put it on line 1.
    let text = first(ADA, 24, "Ada", 1_700_000_000, "one note", "    let x = 1;");

    let blame = Blame::parse(&text);

    assert_eq!(blame.lines(), 24);
    assert_eq!(blame.at(24).map(|c| c.author.as_str()), Some("Ada"));
    assert!(blame.at(1).is_none());
    assert!(!blame.is_uncommitted(1));
}

#[test]
fn the_line_a_record_lands_on_is_the_final_one_and_not_the_original() {
    // A line that moved: it was line 7 in the commit it came from, it is line
    // 2 now. git states BOTH, the original first. Reading the first number
    // puts the commit on line 7 of a file that may not have one -- and the
    // `first`/`again` helpers above cannot catch it, because they write the
    // same number twice, like a line that never moved.
    let text = format!(
        "{ADA} 7 2 1\nauthor Ada\nauthor-time 1700000000\n\
         summary the line moved\nfilename src/lib.rs\n\tmoved line\n"
    );

    let blame = Blame::parse(&text);

    assert_eq!(blame.lines(), 2, "the file is 2 lines, not 7");
    assert_eq!(blame.at(2).map(|c| c.author.as_str()), Some("Ada"));
    assert!(blame.at(7).is_none(), "7 is where the line came FROM");
}

#[test]
fn a_line_of_the_persons_own_text_is_never_read_as_a_field() {
    // Content lines start with a tab and hold the person's code. A line of
    // code reading `author Someone Else` must not become the author.
    let mut text = first(ADA, 1, "Ada", 1_700_000_000, "one note", "fn main() {}");
    text.push_str(&again(ADA, 2, "author Someone Else"));
    text.push_str(&again(ADA, 3, "summary a subject from the code"));

    let blame = Blame::parse(&text);

    let commit = blame.at(1).expect("the commit");
    assert_eq!(commit.author, "Ada");
    assert_eq!(commit.subject, "one note");
}

#[test]
fn nothing_at_all_is_an_empty_blame_and_not_a_panic() {
    let blame = Blame::parse("");

    assert_eq!(blame.lines(), 0);
    assert_eq!(blame.commits(), 0);
    assert!(blame.at(1).is_none());
    assert_eq!(blame, Blame::default());
}

// --- end to end, against the person's own git ------------------------------

/// A repository of its own for each test, built with the person's git.
fn repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-blame-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test folder");
    git(&dir, &["init", "-q", "--initial-branch=main", "."]);
    git(&dir, &["config", "user.email", "nobody@example.invalid"]);
    git(&dir, &["config", "user.name", "Nobody"]);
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
fn two_real_commits_are_told_apart_line_by_line() {
    let dir = repo("two-commits");
    std::fs::write(dir.join("a.rs"), "one\ntwo\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "the first"]);
    std::fs::write(dir.join("a.rs"), "one\ntwo\nthree\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "the second"]);

    let blame = crate::commands::blame(&dir, "a.rs").expect("git blames the file");

    assert_eq!(blame.lines(), 3);
    assert_eq!(blame.commits(), 2);
    assert_eq!(blame.at(1).map(|c| c.subject.as_str()), Some("the first"));
    assert_eq!(blame.at(3).map(|c| c.subject.as_str()), Some("the second"));
    assert_eq!(blame.at(1).map(|c| c.author.as_str()), Some("Nobody"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_line_typed_and_not_committed_is_reported_as_uncommitted_by_real_git() {
    let dir = repo("uncommitted");
    std::fs::write(dir.join("a.rs"), "one\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "the first"]);
    std::fs::write(dir.join("a.rs"), "one\nfresh\n").expect("the file");

    let blame = crate::commands::blame(&dir, "a.rs").expect("git blames the file");

    assert_eq!(blame.lines(), 2);
    assert!(blame.at(1).is_some(), "line 1 is committed");
    assert!(blame.at(2).is_none(), "line 2 is not");
    assert!(blame.is_uncommitted(2));
    assert_eq!(blame.commits(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_the_repository_does_not_track_is_refused_in_gits_own_words() {
    let dir = repo("untracked");
    std::fs::write(dir.join("a.rs"), "one\n").expect("the file");
    git(&dir, &["add", "a.rs"]);
    git(&dir, &["commit", "-q", "-m", "the first"]);

    let refused = crate::commands::blame(&dir, "ghost.rs");

    let why = refused.expect_err("git refuses a file it does not know");
    assert!(!why.trim().is_empty(), "git said nothing");

    let _ = std::fs::remove_dir_all(&dir);
}
