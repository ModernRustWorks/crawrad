---
id: source-control-file-at
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::file_at"
tags: []
signature: "pub fn file_at (& self , at : usize) -> Option < PathBuf >"
---

The file a drawn line is about, for opening it in the editor.

Nothing for a heading, and nothing for a file git says is gone: there
is no file on disk to open, and an editor opening an empty buffer over
a deleted path is how a deletion gets undone by accident.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
