//! The caret line's blame (#153): the words, and when git is asked again.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;
use crate::source_control::SourceControl;

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}: {done:?}");
}

struct Repo(PathBuf);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn repo(name: &str) -> Repo {
    let root =
        std::env::temp_dir().join(format!("crawrad-line-blame-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("folder");
    git(&root, &["init", "--initial-branch", "main"]);
    git(&root, &["config", "user.email", "test@example.invalid"]);
    git(&root, &["config", "user.name", "Ana"]);
    git(&root, &["config", "commit.gpgsign", "false"]);
    std::fs::write(root.join("a.rs"), "one\ntwo\n").expect("write");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "the first two"]);
    Repo(root)
}

fn at<'a>(sc: &'a SourceControl, file: &Path) -> (Option<&'a Path>, Option<String>) {
    (sc.root(), sc.relative(file))
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

#[test]
fn ago_takes_the_largest_whole_unit() {
    assert_eq!(ago(100, 100), "just now");
    assert_eq!(ago(100 + 59, 100), "just now");
    assert_eq!(ago(60, 0), "1 minute ago");
    assert_eq!(ago(2 * 3600 + 5, 0), "2 hours ago");
    assert_eq!(ago(3 * 24 * 3600, 0), "3 days ago");
    assert_eq!(ago(14 * 24 * 3600, 0), "2 weeks ago");
    assert_eq!(ago(400 * 24 * 3600, 0), "1 year ago");
    // A clock behind the commit is not a negative age.
    assert_eq!(ago(0, 500), "just now");
}

#[test]
fn the_caret_line_names_its_commit_and_a_new_line_says_uncommitted() {
    let r = repo("names");
    let mut sc = SourceControl::default();
    sc.open(&r.0).expect("read");
    let file = r.0.join("a.rs");
    let mut lb = LineBlame::default();

    let said = lb
        .text(at(&sc, &file), &file, 1, false, now())
        .expect("line 2 is blamed");
    assert!(
        said.starts_with("    Ana, "),
        "kept apart from the code: {said:?}"
    );
    assert!(said.ends_with("\u{2022} the first two"), "{said}");

    std::fs::write(&file, "one\ntwo\nthree\n").expect("edit");
    assert_eq!(
        lb.text(at(&sc, &file), &file, 2, false, now()).as_deref(),
        Some("    You, not committed yet"),
        "writing the file must make it blame again"
    );
    assert_eq!(
        lb.text(at(&sc, &file), &file, 9, false, now()),
        None,
        "past the end"
    );
}

#[test]
fn a_commit_from_outside_the_ide_is_seen_without_touching_the_file() {
    let r = repo("index");
    let mut sc = SourceControl::default();
    sc.open(&r.0).expect("read");
    let file = r.0.join("a.rs");
    std::fs::write(&file, "one\ntwo\nthree\n").expect("edit");
    let mut lb = LineBlame::default();
    assert_eq!(
        lb.text(at(&sc, &file), &file, 2, false, now()).as_deref(),
        Some("    You, not committed yet")
    );

    // A terminal beside the IDE commits: the file is not written again, the
    // index is, and that is what must make the answer move.
    git(&r.0, &["commit", "-am", "the third"]);
    let said = lb
        .text(at(&sc, &file), &file, 2, false, now())
        .expect("blamed");
    assert!(said.ends_with("the third"), "{said}");
}

#[test]
fn unsaved_edits_and_files_outside_git_say_nothing() {
    let r = repo("quiet");
    let mut sc = SourceControl::default();
    sc.open(&r.0).expect("read");
    let mut lb = LineBlame::default();
    assert_eq!(
        lb.text(
            at(&sc, &r.0.join("a.rs")),
            &r.0.join("a.rs"),
            0,
            true,
            now()
        ),
        None
    );

    std::fs::write(r.0.join("new.rs"), "x\n").expect("write");
    assert_eq!(
        lb.text(
            at(&sc, &r.0.join("new.rs")),
            &r.0.join("new.rs"),
            0,
            false,
            now()
        ),
        None
    );

    let nowhere = SourceControl::default();
    assert_eq!(
        lb.text(
            at(&nowhere, &r.0.join("a.rs")),
            &r.0.join("a.rs"),
            0,
            false,
            now()
        ),
        None
    );
}

#[test]
fn the_debugger_s_values_win_the_place_after_the_line() {
    let r = repo("beside");
    let mut sc = SourceControl::default();
    let file = r.0.join("a.rs");
    let at = (r.0.as_path(), file.as_path());
    let none = || (None, Vec::new());

    let stopped = (Some(1), vec![(1, "total = 3".to_string())]);
    assert_eq!(
        sc.beside_lines(stopped.clone(), at, (Some(0), false)),
        stopped
    );

    let (line, texts) = sc.beside_lines(none(), at, (Some(0), false));
    assert_eq!(line, None);
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert_eq!(texts[0].0, 0, "on the caret's line");
    assert!(texts[0].1.ends_with("the first two"), "{texts:?}");

    assert_eq!(sc.beside_lines(none(), at, (None, false)), none());
    assert_eq!(sc.beside_lines(none(), at, (Some(0), true)), none());
}

/// Nobody called `open`: the project was opened by a way that does not
/// refresh the panel (measured on the running IDE, `project.open` over MCP),
/// and the blame must still find the repository.
#[test]
fn a_project_opened_any_way_is_followed() {
    let r = repo("follow");
    let file = r.0.join("a.rs");
    let mut sc = SourceControl::default();
    let (_, texts) = sc.beside_lines((None, Vec::new()), (&r.0, &file), (Some(0), false));
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert!(sc.root().is_some(), "the repository was found");
}

#[test]
fn a_long_subject_is_cut_so_the_line_does_not_wrap() {
    let commit = crawrad_vcs::log::Commit {
        hash: "abc".to_string(),
        author: "Ana".to_string(),
        when: 0,
        subject: "feat(vcs): the panel can see who last touched each line (#153) (#242)"
            .to_string(),
    };
    let said = say(&commit, 0);
    assert!(said.ends_with('\u{2026}'), "{said}");
    let subject = said.split('\u{2022}').nth(1).unwrap_or("").trim();
    assert_eq!(subject.chars().count(), SUBJECT_CHARS, "{subject}");
}
