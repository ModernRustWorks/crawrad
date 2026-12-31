//! The `[lints]` table: read, changed, and obeyed by cargo (#167).

use crate::lints::{Level, Lints};

/// A manifest with a comment, two tools and both written forms.
const MANIFEST: &str = "\
[package]
name = \"example\"
version = \"0.1.0\"
edition = \"2024\"

# lints the house insists on
[lints.rust]
# the house rule, and this comment has to survive a level change
unsafe_code = \"forbid\"
unused_imports = { level = \"warn\", priority = -1 }

[lints.clippy]
all = { level = \"deny\", priority = -1 }

[dependencies]
serde = \"1\"
";

fn read(text: &str) -> Lints {
    Lints::of_manifest(text).expect("the manifest parses")
}

#[test]
fn a_manifest_with_no_lints_at_all_lists_none() {
    let lints = read("[package]\nname = \"x\"\n");

    assert!(lints.listed().is_empty());
    assert!(!lints.inherits_the_workspace());
}

#[test]
fn both_written_forms_are_read_and_the_short_one_means_priority_zero() {
    let listed = read(MANIFEST).listed();

    let names: Vec<_> = listed
        .iter()
        .map(|lint| (lint.tool.as_str(), lint.name.as_str(), lint.priority))
        .collect();
    assert_eq!(
        names,
        vec![
            ("rust", "unsafe_code", 0),
            ("rust", "unused_imports", -1),
            ("clippy", "all", -1),
        ],
        "the manifest's own order, and the short form is priority 0"
    );
    assert_eq!(listed[0].level, Level::Forbid);
    assert_eq!(listed[2].level, Level::Deny);
}

#[test]
fn a_level_word_cargo_would_not_take_is_not_listed() {
    // `force-warn` is a real rustc level and the manifest does NOT take it.
    // Listing it would offer the person a setting that never worked.
    let lints = read("[lints.rust]\nunused_imports = \"force-warn\"\nunsafe_code = \"deny\"\n");

    let listed = lints.listed();
    assert_eq!(listed.len(), 1, "listed {listed:?}");
    assert_eq!(listed[0].name, "unsafe_code");
}

#[test]
fn everything_that_is_not_the_lint_comes_back_byte_for_byte() {
    // A settings page that reformatted the manifest is a page nobody turns
    // on twice.
    let mut lints = read(MANIFEST);

    lints
        .set("rust", "unsafe_code", Level::Deny, None)
        .expect("set");

    let written = lints.written();
    assert_eq!(
        written.replace("unsafe_code = \"deny\"", "unsafe_code = \"forbid\""),
        MANIFEST,
        "something other than the level moved:\n{written}"
    );
}

#[test]
fn a_comment_inside_the_table_survives_a_lint_being_added() {
    let mut lints = read(MANIFEST);

    lints
        .set("rust", "missing_docs", Level::Warn, None)
        .expect("set");

    let written = lints.written();
    assert!(
        written.contains("# the house rule, and this comment has to survive a level change"),
        "the comment is gone:\n{written}"
    );
    assert!(written.contains("missing_docs = \"warn\""));
}

#[test]
fn a_new_lint_is_written_in_the_short_form() {
    // What a person writes by hand. A table for a lint with no priority is
    // noise in their file.
    let mut lints = read(MANIFEST);

    lints
        .set("clippy", "enum_glob_use", Level::Deny, None)
        .expect("set");

    assert!(
        lints.written().contains("enum_glob_use = \"deny\""),
        "{}",
        lints.written()
    );
}

#[test]
fn setting_the_level_keeps_a_priority_that_was_already_there() {
    // THE one that matters. A page offering to change the level must not
    // quietly reorder what the compiler is told.
    let mut lints = read(MANIFEST);

    lints.set("clippy", "all", Level::Warn, None).expect("set");

    let listed = lints.listed();
    let all = listed
        .iter()
        .find(|lint| lint.name == "all")
        .expect("clippy::all is still there");
    assert_eq!(all.level, Level::Warn);
    assert_eq!(
        all.priority,
        -1,
        "the priority was dropped:\n{}",
        lints.written()
    );
}

#[test]
fn a_priority_that_is_asked_for_is_written_in_the_long_form() {
    let mut lints = read("[package]\nname = \"x\"\n");

    lints
        .set("clippy", "all", Level::Deny, Some(-1))
        .expect("set");

    let written = lints.written();
    assert!(written.contains("level = \"deny\""), "{written}");
    assert!(written.contains("priority = -1"), "{written}");
}

#[test]
fn a_priority_of_zero_is_written_short_because_zero_is_what_cargo_assumes() {
    let mut lints = read("[package]\nname = \"x\"\n");

    lints
        .set("rust", "unsafe_code", Level::Forbid, Some(0))
        .expect("set");

    assert_eq!(lints.listed()[0].priority, 0, "{}", lints.written());
    assert!(
        lints.written().contains("unsafe_code = \"forbid\""),
        "{}",
        lints.written()
    );
}

#[test]
fn setting_the_same_lint_twice_changes_it_in_place() {
    let mut lints = read(MANIFEST);

    lints
        .set("rust", "unsafe_code", Level::Deny, None)
        .expect("once");
    lints
        .set("rust", "unsafe_code", Level::Allow, None)
        .expect("twice");

    let listed = lints.listed();
    let how_many = listed
        .iter()
        .filter(|lint| lint.name == "unsafe_code")
        .count();
    assert_eq!(how_many, 1, "a duplicate was added:\n{}", lints.written());
    assert_eq!(listed[0].level, Level::Allow);
}

#[test]
fn no_empty_lints_header_is_added_above_the_tool_table() {
    // `[lints.rust]` is what a person writes. A bare `[lints]` above it is
    // a line the IDE put there and they did not.
    let mut lints = read("[package]\nname = \"x\"\n");

    lints
        .set("rust", "unsafe_code", Level::Forbid, None)
        .expect("set");

    let written = lints.written();
    assert!(
        !written.lines().any(|line| line.trim() == "[lints]"),
        "an empty header was added:\n{written}"
    );
    assert!(written.contains("[lints.rust]"), "{written}");
}

#[test]
fn a_lints_header_the_person_wrote_is_kept() {
    // `[lints]` on its own line is theirs. Forcing the table implicit to
    // avoid adding one would DELETE theirs, which is the same class of harm
    // read the other way round.
    let mut lints =
        read("[package]\nname = \"x\"\n\n[lints]\n\n[lints.rust]\nunsafe_code = \"forbid\"\n");

    lints
        .set("clippy", "enum_glob_use", Level::Deny, None)
        .expect("set");

    let written = lints.written();
    assert!(
        written.lines().any(|line| line.trim() == "[lints]"),
        "their own header was deleted:\n{written}"
    );
}

#[test]
fn a_manifest_that_takes_its_lints_from_the_workspace_refuses_and_teaches_the_fix() {
    // Writing the lint anyway produces a file cargo refuses to PARSE, which
    // breaks every other command in the IDE until somebody edits it by hand.
    let mut lints = read("[package]\nname = \"x\"\n\n[lints]\nworkspace = true\n");
    assert!(lints.inherits_the_workspace());

    let said = lints
        .set("clippy", "all", Level::Deny, None)
        .expect_err("it has to refuse");

    assert!(said.contains("[workspace.lints.clippy]"), "said {said:?}");
    assert!(said.contains("workspace = true"), "said {said:?}");
    assert_eq!(
        lints.written(),
        "[package]\nname = \"x\"\n\n[lints]\nworkspace = true\n",
        "it refused but wrote anyway"
    );
}

#[test]
fn removing_says_whether_it_was_there_and_leaves_the_tool_table_behind() {
    // The comment lives in that table, and an empty one costs the build
    // nothing.
    let mut lints = read(MANIFEST);

    assert!(lints.remove("rust", "unsafe_code"));
    assert!(!lints.remove("rust", "unsafe_code"), "twice is false");
    assert!(!lints.remove("rust", "never_was_here"));

    let written = lints.written();
    assert!(written.contains("[lints.rust]"), "{written}");
    assert!(
        written.contains("# lints the house insists on"),
        "the table's own comment went with the lint:\n{written}"
    );
    // The comment ABOVE the lint describes that lint, and TOML attaches it
    // to that entry. It goes when the lint goes, and that is right: a note
    // explaining a forbidden lint is noise once nothing is forbidden. The
    // table's own comment, above the header, stays.
    assert!(
        !written.contains("# the house rule"),
        "the lint's own comment outlived the lint:\n{written}"
    );
    assert!(!written.contains("unsafe_code"), "{written}");
}

// --- and now the only test that proves the point of the issue -------------

/// A scratch crate with one `unsafe` block in it.
///
/// Outside the repository, with a `[workspace]` of its own, so this
/// workspace does not adopt it.
fn crate_with_unsafe_code(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-lints-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("the scratch folder");
    std::fs::write(
        dir.join("src/lib.rs"),
        "pub fn count() -> i32 {\n    static mut SEEN: i32 = 0;\n    unsafe {\n        SEEN += 1;\n        SEEN\n    }\n}\n",
    )
    .expect("the source");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\n\n[package]\nname = \"scratch\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("the manifest");
    dir
}

/// What `cargo check` made of the crate: whether it built.
fn cargo_accepts(dir: &std::path::Path) -> (bool, String) {
    let said = std::process::Command::new("cargo")
        .args(["check", "--quiet", "--offline"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .output()
        .expect("cargo runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    );
    (said.status.success(), text)
}

#[test]
fn cargo_obeys_what_this_model_wrote() {
    // The issue asks for settings that `cargo` and CI obey. A model that
    // writes a table cargo ignores -- or refuses -- would pass every test
    // above and deliver nothing. So: write a real level into a real crate
    // and ask cargo.
    let dir = crate_with_unsafe_code("obeys");
    let manifest = dir.join("Cargo.toml");

    let (before, said) = cargo_accepts(&dir);
    assert!(
        before,
        "the scratch crate has to build to begin with:\n{said}"
    );

    let text = std::fs::read_to_string(&manifest).expect("read");
    let mut lints = read(&text);
    lints
        .set("rust", "unsafe_code", Level::Forbid, None)
        .expect("set");
    std::fs::write(&manifest, lints.written()).expect("write");

    let (forbidden, said) = cargo_accepts(&dir);
    assert!(
        !forbidden,
        "cargo built a crate whose manifest forbids unsafe code:\n{said}"
    );
    assert!(
        said.contains("`unsafe` block"),
        "it failed for some other reason:\n{said}"
    );

    // And back again, through the same door.
    let text = std::fs::read_to_string(&manifest).expect("read");
    let mut lints = read(&text);
    lints
        .set("rust", "unsafe_code", Level::Allow, None)
        .expect("set");
    std::fs::write(&manifest, lints.written()).expect("write");

    let (allowed, said) = cargo_accepts(&dir);
    assert!(allowed, "cargo still refused after allow:\n{said}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cargo_parses_the_long_form_this_model_writes() {
    // The short form is proven above. The long form is a different shape in
    // the file, and a shape cargo cannot parse breaks every other command.
    let dir = crate_with_unsafe_code("longform");
    let manifest = dir.join("Cargo.toml");

    let text = std::fs::read_to_string(&manifest).expect("read");
    let mut lints = read(&text);
    lints
        .set("clippy", "all", Level::Deny, Some(-1))
        .expect("set");
    lints
        .set("rust", "unused_imports", Level::Warn, Some(-1))
        .expect("set");
    std::fs::write(&manifest, lints.written()).expect("write");

    let said = std::process::Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
        ])
        .current_dir(&dir)
        .output()
        .expect("cargo runs");
    assert!(
        said.status.success(),
        "cargo could not read the manifest:\n{}",
        String::from_utf8_lossy(&said.stderr)
    );

    let _ = std::fs::remove_dir_all(&dir);
}
