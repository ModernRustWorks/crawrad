---
id: diagnostics-model-same-file
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 315
author: 
created: 
title: "same_file"
tags: []
signature: "pub fn same_file (a : & Path , b : & Path) -> bool"
---

Whether two paths name the same file.

Component by component, the drive letter's case ignored on Windows, so the
language server's `file:///e:/...` and the editor's `E:\...` meet. A mark
is drawn only in the file its path names: comparing names alone drew one
file's errors in another.

# Examples

```rust
use std::path::Path;
use crawrad_project::diagnostics_model::same_file;

assert!(same_file(Path::new("src/lib.rs"), Path::new("src/lib.rs")));
assert!(!same_file(Path::new("a/src/lib.rs"), Path::new("b/src/lib.rs")));
```
