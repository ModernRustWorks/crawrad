//! # `crawrad`: the notes behind `#[note]`, from the command line
//!
//! [`crawrad-note`] keeps an item's documentation in `.crawrad/notes/<id>.md`
//! and turns it into rustdoc at compile time. This crate is the command that
//! looks after those files when the CrawRAD IDE is not there to do it:
//!
//! - [`create_note`] writes a new note with its front matter already filled in;
//! - [`scan_notes`] finds orphan notes, dangling anchors, kind mismatches and
//!   stale signatures, without compiling anything;
//! - [`extract_notes`] turns `///` comments into notes and leaves anchors;
//! - [`inline_notes`] does the reverse.
//!
//! And [`lint()`] runs `cargo clippy` and counts the findings by lint, for
//! the `[lints]` table those settings live in.
//!
//! The binary is `crawrad`; `crawrad --help` lists its commands.
//!
//! [`crawrad-note`]: https://crates.io/crates/crawrad-note

// No `unsafe`, and the compiler guarantees it, as in every crate of this house.
#![forbid(unsafe_code)]

pub mod create;
pub mod lint;
pub mod lint_baseline;
pub mod lint_rules;
pub mod note;
pub mod sarif;

pub use create::{CreatedNote, create_note};
pub use lint::{
    Finding, LintReport, lint, lint_with_rules, lint_with_rules_reporting, run_analyzer,
};
pub use note::{
    BrokenLink, DanglingAnchor, ExtractReport, ExtractedNote, InlineReport, InlinedNote,
    KindMismatch, MissingDoc, NoteEntry, NoteReport, SkippedDoc, SkippedNote, StaleSignature,
    broken_links, broken_links_from_cargo_json, extract_notes, inline_notes, missing_docs,
    resign as resign_notes, scan as scan_notes,
};

#[cfg(test)]
#[path = "test/note/test.rs"]
mod note_test;

#[cfg(test)]
#[path = "test/create/test.rs"]
mod create_test;
