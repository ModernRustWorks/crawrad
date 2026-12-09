---
id: source-control-short-name
kind: doc
target_file: src/source_control.rs
line_hint: 876
author: 
created: 
title: "short_name"
tags: []
signature: "pub fn short_name (name : & str) -> String"
---

The name as a row shows it: the end of it, with the rest replaced.

The rule here used to be that the name is NEVER cut, because it is the thing
the person is looking for. That was measured and found wrong on 09/12/2026,
on the running IDE, with the note files of this repository: a 48-character
name ate the row, took the Discard and Stage buttons off the panel with it,
and ran under the scroll bar. **A name nobody can act on is worse than a
name with its head cut off.**

The END stays, as for the folder, because that is the part that tells files
apart -- two notes of one module share everything but their tail -- and
because the extension lives there.

The whole name is still in `FileRow::path`, which is what the MCP read and
every command use. Nothing downstream sees a cut name.

The folder's room is then counted against the name the row will SHOW, not
the one on disk: a cut name leaves room the folder may have.

# Examples

```rust
use crawrad_host::source_control::{NAME_ROOM, short_name};

// A name that fits is left alone.
assert_eq!(short_name("main.rs"), "main.rs");

// One that does not is cut from the FRONT, and says so.
let long = "a".repeat(NAME_ROOM + 10) + "-tail.md";
let shown = short_name(&long);
assert_eq!(shown.chars().count(), NAME_ROOM);
assert!(shown.ends_with("-tail.md"));
```
