//! Tests for `crawrad note new`: the note it writes must be one the macro and
//! the scanner accept, and it must never overwrite a note.

use crate::{create_note, scan_notes};
use crawrad_note_format::{NoteFile, NoteKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempCrate(PathBuf);

impl Drop for TempCrate {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_crate(name: &str, dependencies: &str) -> TempCrate {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "crawrad-test-create-{name}-{}-{id}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("create src");
    std::fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependencies}"
        ),
    )
    .expect("write Cargo.toml");
    TempCrate(dir)
}

#[test]
fn a_new_doc_note_parses_as_a_declared_doc_note() {
    let tc = temp_crate("doc", "");
    let created = create_note(&tc.0, "sum", NoteKind::Doc, Some("Sum")).expect("created");

    assert_eq!(
        created.path,
        tc.0.join(".crawrad").join("notes").join("sum.md")
    );
    assert_eq!(created.anchor, "#[crawrad_note::note(\"sum\")]");

    let text = std::fs::read_to_string(&created.path).expect("read note");
    let note = NoteFile::parse(&text).expect("the macro's parser accepts it");
    assert_eq!(note.id, "sum");
    assert_eq!(note.kind, NoteKind::Doc);
    // Without `kind` in the header the note would be internal and fail the
    // build under an anchor: the reason this command exists.
    assert!(note.kind_declared, "kind must be written:\n{text}");
    assert_eq!(note.title, "Sum");
    assert!(note.body.contains("# Examples"), "doc body:\n{}", note.body);
}

#[test]
fn the_title_defaults_to_the_id_and_internal_has_no_examples() {
    let tc = temp_crate("internal", "");
    let created = create_note(&tc.0, "why-cache", NoteKind::Internal, None).expect("created");
    let note =
        NoteFile::parse(&std::fs::read_to_string(&created.path).expect("read")).expect("parses");
    assert_eq!(note.kind, NoteKind::Internal);
    assert_eq!(note.title, "why-cache");
    assert!(
        !note.body.contains("```"),
        "an internal note carries no doctest"
    );
}

#[test]
fn an_existing_note_is_never_overwritten() {
    let tc = temp_crate("exists", "");
    let first = create_note(&tc.0, "sum", NoteKind::Doc, None).expect("created");
    std::fs::write(&first.path, "---\nid: sum\nkind: doc\n---\n\nMine.\n").expect("edit");

    let err = create_note(&tc.0, "sum", NoteKind::Doc, None).expect_err("refused");
    assert!(err.contains("already exists"), "{err}");
    let kept = std::fs::read_to_string(&first.path).expect("read");
    assert!(
        kept.contains("Mine."),
        "the user's text was overwritten:\n{kept}"
    );
}

#[test]
fn bad_ids_comments_and_missing_crates_are_refused() {
    let tc = temp_crate("refuse", "");
    let bad = create_note(&tc.0, "has space", NoteKind::Doc, None).expect_err("bad id");
    assert!(bad.contains("[A-Za-z0-9_-]+"), "{bad}");

    let comment = create_note(&tc.0, "c", NoteKind::Comment, None).expect_err("comment");
    assert!(comment.contains("doc"), "{comment}");

    let nowhere = tc.0.join("not-a-crate");
    let missing = create_note(&nowhere, "sum", NoteKind::Doc, None).expect_err("no crate");
    assert!(missing.contains("no Cargo.toml"), "{missing}");
    assert!(!nowhere.exists(), "nothing is written outside a crate");
}

#[test]
fn the_dependency_hint_reads_the_manifest() {
    let without = temp_crate("nodep", "crawrad-note-format = \"0.1\"\n");
    let c = create_note(&without.0, "a", NoteKind::Doc, None).expect("created");
    assert!(!c.has_dependency, "crawrad-note-format is not crawrad-note");

    let plain = temp_crate("plain", "crawrad-note = \"0.1\"\n");
    assert!(
        create_note(&plain.0, "a", NoteKind::Doc, None)
            .expect("c")
            .has_dependency
    );

    let workspace = temp_crate("ws", "crawrad-note.workspace = true\n");
    assert!(
        create_note(&workspace.0, "a", NoteKind::Doc, None)
            .expect("c")
            .has_dependency
    );
}

#[test]
fn the_scanner_sees_the_new_note_as_an_orphan_until_it_is_anchored() {
    let tc = temp_crate("scan", "crawrad-note = \"0.1\"\n");
    std::fs::write(
        tc.0.join("src/lib.rs"),
        "pub fn sum(a: i32, b: i32) -> i32 { a + b }\n",
    )
    .expect("write lib");
    create_note(&tc.0, "sum", NoteKind::Doc, None).expect("created");

    let before = scan_notes(&tc.0).expect("scan");
    assert!(
        before.has_problems(),
        "an unanchored note is an orphan:\n{before}"
    );

    std::fs::write(
        tc.0.join("src/lib.rs"),
        "use crawrad_note::note;\n\n#[note(\"sum\")]\npub fn sum(a: i32, b: i32) -> i32 { a + b }\n",
    )
    .expect("anchor");
    let after = scan_notes(&tc.0).expect("scan");
    assert!(
        !after.has_problems(),
        "anchored, the note is clean:\n{after}"
    );
}
