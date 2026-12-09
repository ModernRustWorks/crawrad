# crawrad-note-format

The note file, and nothing else: YAML front matter plus a Markdown body, read
and written the same way by three readers — the `#[note("id")]` macro, the
`crawrad note --check` command, and the IDE that edits the files.

A **note** is documentation that lives beside the code instead of inside it. It
sits in `.crawrad/notes/<id>.md`, and an item in the source carries only the
anchor:

```rust
#[crawrad_note::note("sum")]
pub fn sum(a: i32, b: i32) -> i32 { a + b }
```

Most projects want [`crawrad-note`](https://crates.io/crates/crawrad-note), the
macro. This crate is the format underneath it, published separately so a tool
can read and write notes **without** pulling in a proc-macro crate: a linter, a
documentation site generator, an editor plugin, a CI check of your own.

## The file

```markdown
---
id: sum
kind: doc
title: "Sum"
signature: "pub fn sum(a: i32, b: i32) -> i32"
---

Computes the arithmetic sum of two 32-bit signed integers.
```

| key | what it is |
|---|---|
| `id` | the anchor's name; `[A-Za-z0-9_-]+`, and it must match the file name |
| `kind` | `doc` becomes rustdoc; `internal` is a working note and is **refused** when an item anchors to it |
| `title` | a heading for the IDE's list; it is not emitted into the documentation |
| `signature` | the item's signature when the note was saved, so the build can warn when the code moved on without the note |

## What this crate gives you

- `NoteFile::parse(text)` — front matter and body, with the errors a person can act on; `NoteFile::to_markdown()` writes one back.
- `note_path(crate_dir, id)` — where a note belongs: `<crate_dir>/.crawrad/notes/<id>.md`, per crate, so a workspace keeps each crate's notes with that crate.
- `validate_id(id)` — the one rule an id has to obey, so three readers never disagree about it.
- `rustdoc::item_facts` and `rustdoc::doc_problems` — what rustdoc expects of a note: a summary, and an `# Errors` or `# Panics` section where the item earns one.
- `stale_signature(..)` and `item_signature(..)` — behind the `syn` feature: whether the code moved on without the note.

## Licence

MIT or Apache-2.0, at your option.
