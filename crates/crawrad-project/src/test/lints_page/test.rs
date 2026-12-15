//! The Lints page (#167): rows from the manifest, changes kept until OK.

use std::path::PathBuf;

use super::*;

struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn project(name: &str, manifest: &str) -> Project {
    let dir =
        std::env::temp_dir().join(format!("crawrad-lints-page-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    std::fs::write(dir.join("Cargo.toml"), manifest).expect("manifest");
    Project(dir)
}

const MANIFEST: &str = "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n\
[lints.rust]\nunsafe_code = \"forbid\"\n\n\
# the team's choice\n[lints.clippy]\nunwrap_used = \"deny\"\n";

#[test]
fn the_rows_are_the_table_with_the_last_build_s_counts() {
    let p = project("rows", MANIFEST);
    let found = crate::diagnostics_model::Diagnostic {
        severity: crate::diagnostics_model::Severity::Warning,
        message: String::new(),
        location: None,
        rendered: String::new(),
        lint: Some("clippy::unwrap_used".to_string()),
        fixes: Vec::new(),
    };
    let page = LintsPage::open(&p.0, Some(&[found.clone(), found]));
    assert!(page.editable());
    assert_eq!(
        page.rows(),
        vec![
            ("rust::unsafe_code".to_string(), 3, None),
            ("clippy::unwrap_used".to_string(), 2, Some(2)),
        ]
    );
}

#[test]
fn nothing_is_written_until_save_and_comments_survive() {
    let p = project("save", MANIFEST);
    let mut page = LintsPage::open(&p.0, None);
    page.level(1, 1).expect("warn");
    page.add("clippy::expect-used").expect("added");
    page.remove(0).expect("removed");
    assert_eq!(
        std::fs::read_to_string(p.0.join("Cargo.toml")).expect("read"),
        MANIFEST,
        "a Cancel must leave the file as it was"
    );

    assert_eq!(page.save(), Ok(true));
    let text = std::fs::read_to_string(p.0.join("Cargo.toml")).expect("read");
    assert!(text.contains("# the team's choice"), "{text}");
    assert!(text.contains("unwrap_used = \"warn\""), "{text}");
    assert!(
        text.contains("expect_used = \"warn\""),
        "the dash is a manifest's underscore: {text}"
    );
    assert!(!text.contains("unsafe_code"), "{text}");
}

#[test]
fn a_bare_name_is_rustc_s_and_a_bad_name_says_how_to_write_it() {
    let p = project("add", MANIFEST);
    let mut page = LintsPage::open(&p.0, None);
    page.add("missing_docs").expect("added");
    assert!(page.rows().iter().any(|(k, ..)| k == "rust::missing_docs"));
    let why = page.add("not a lint").expect_err("refused");
    assert!(why.contains("clippy::name"), "{why}");
    assert_eq!(
        LintsPage::open(&p.0, None).save(),
        Ok(false),
        "unchanged: not written"
    );
}

#[test]
fn a_package_that_inherits_the_workspace_s_lints_is_read_only() {
    let p = project(
        "ws",
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n[lints]\nworkspace = true\n",
    );
    let mut page = LintsPage::open(&p.0, None);
    assert!(!page.editable());
    assert!(page.note().contains("workspace"), "{}", page.note());
    assert!(page.add("clippy::unwrap_used").is_err());
}

#[test]
fn a_refusal_is_said_over_the_list_until_the_next_change() {
    let p = project("refused", MANIFEST);
    let mut page = LintsPage::open(&p.0, None);
    let done = page.add("not a lint");
    let (note, ..) = page.answer(done);
    assert!(note.contains("clippy::name"), "{note}");
    let done = page.add("clippy::expect_used");
    let (note, ..) = page.answer(done);
    assert!(
        note.contains("[lints]"),
        "back to the page's own line: {note}"
    );
}

#[test]
fn applying_strict_profile_merges_and_sets_pedantic_priority() {
    let manifest = "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n\
        [lints.clippy]\nunwrap_used = \"warn\"\nneedless_return = \"allow\"\n";
    let p = project("profile-strict", manifest);
    let mut page = LintsPage::open(&p.0, None);
    page.profile(0).expect("apply Strict profile");

    assert_eq!(
        std::fs::read_to_string(p.0.join("Cargo.toml")).expect("read"),
        manifest,
        "nothing is written to disk before save"
    );

    let rows = page.rows();
    assert!(
        rows.iter()
            .any(|(key, level, _)| key == "clippy::unwrap_used" && *level == 2),
        "unwrap_used must be updated to deny: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|(key, level, _)| key == "clippy::needless_return" && *level == 0),
        "needless_return must remain allow after merge: {rows:?}"
    );

    assert_eq!(page.save(), Ok(true));
    let written = std::fs::read_to_string(p.0.join("Cargo.toml")).expect("read");
    assert!(
        written.contains("pedantic = { level = \"warn\", priority = -1 }"),
        "pedantic must be written with priority -1: {written}"
    );
}

#[test]
fn profile_index_past_the_end_changes_nothing() {
    let p = project("profile-oob", MANIFEST);
    let mut page = LintsPage::open(&p.0, None);
    let before = page.rows();
    assert_eq!(page.profile(99), Ok(()));
    assert_eq!(page.rows(), before);
    assert_eq!(page.save(), Ok(false));
    assert_eq!(
        std::fs::read_to_string(p.0.join("Cargo.toml")).expect("read"),
        MANIFEST
    );
}
