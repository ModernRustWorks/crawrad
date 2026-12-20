---
id: diagnostics-model-marks-in
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 81
author: 
created: 
title: "marks_in"
tags: []
signature: "pub fn marks_in (diags : & [Diagnostic] , root : & Path , file : & Path) -> Vec < (usize , usize , bool) >"
---

Extracts editor diagnostic marks for the given file path.

The build's diagnostics of `file`: cargo names a file relative to the
workspace `root`, so each place is joined to `root` and matched by full
path via `same_file`. By name alone, two crates' `lib.rs` took each
other's marks.
as the editor marks them without a language server: (0-based line,
0-based column, error?). The build gives a place, not a range; the mark
is 8 bytes from it.

# Examples

```rust
use std::path::Path;
use crawrad_project::diagnostics_model::marks_in;

let marks = marks_in(&[], Path::new("/ws"), Path::new("/ws/src/main.rs"));
assert!(marks.is_empty());
```
