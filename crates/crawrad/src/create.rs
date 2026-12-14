//! `crawrad note new`: a note file with its front matter already written.
//!
//! Without the IDE, the front matter was the part people got wrong by hand: a
//! missing `kind` makes the note internal, and an internal note under an
//! anchor fails the build. This writes it through the same writer the IDE and
//! the extractor use, so the three never disagree on the format.

use std::path::{Path, PathBuf};

use crawrad_note_format::{NoteFile, NoteKind, note_path, validate_id};

/// What [`create_note`] wrote, and what the user still has to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedNote {
    /// The note file, `<root>/.crawrad/notes/<id>.md`.
    pub path: PathBuf,
    /// The anchor to put on the item: `#[crawrad_note::note("<id>")]`.
    pub anchor: String,
    /// `false` when `Cargo.toml` does not depend on `crawrad-note` yet.
    pub has_dependency: bool,
}

/// The body a new note starts with: one line that says what is still missing.
///
/// A doc note's body becomes the item's rustdoc, so the placeholder is written
/// to be noticed in `cargo doc` if it is never replaced.
fn placeholder(kind: NoteKind) -> &'static str {
    match kind {
        NoteKind::Doc => {
            "TODO: one sentence that says what the item does.\n\n# Examples\n\n```rust\n// TODO\n```"
        }
        _ => "TODO: the context a reader of this code needs.",
    }
}

/// Writes `<root>/.crawrad/notes/<id>.md` with its front matter filled in.
///
/// `root` is the crate folder, the one with `Cargo.toml`. `title` defaults to
/// the id. An existing note is never overwritten.
///
/// # Errors
///
/// Returns an error when `root` has no `Cargo.toml`, when the id is not
/// `[A-Za-z0-9_-]+`, when `kind` is neither `doc` nor `internal`, when the
/// note already exists, or when the file cannot be written.
pub fn create_note(
    root: &Path,
    id: &str,
    kind: NoteKind,
    title: Option<&str>,
) -> Result<CreatedNote, String> {
    let manifest = root.join("Cargo.toml");
    let cargo_text = std::fs::read_to_string(&manifest)
        .map_err(|_| format!("{}: no Cargo.toml found", root.display()))?;
    validate_id(id)?;
    if kind == NoteKind::Comment {
        return Err("a comment note belongs to the IDE; use `doc` or `internal`".to_string());
    }

    let path = note_path(root, id);
    if path.exists() {
        return Err(format!(
            "{} already exists; edit it instead",
            path.display()
        ));
    }

    let file = NoteFile {
        id: id.to_string(),
        kind,
        kind_declared: true,
        title: title.unwrap_or(id).to_string(),
        body: placeholder(kind).to_string(),
        ..NoteFile::default()
    };

    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    std::fs::write(&path, file.to_markdown())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;

    Ok(CreatedNote {
        path,
        anchor: format!("#[crawrad_note::note(\"{id}\")]"),
        has_dependency: depends_on_crawrad_note(&cargo_text),
    })
}

/// Whether a `Cargo.toml` lists `crawrad-note` under `[dependencies]`.
///
/// `crawrad-note-format` does not count. A manifest that does not parse
/// answers `false`: the hint to add the dependency is then printed, which is
/// harmless, and cargo itself will say what is wrong with the file.
fn depends_on_crawrad_note(cargo_text: &str) -> bool {
    toml::from_str::<toml::Table>(cargo_text)
        .ok()
        .and_then(|t| t.get("dependencies").and_then(|d| d.as_table()).cloned())
        .is_some_and(|deps| deps.contains_key("crawrad-note"))
}
