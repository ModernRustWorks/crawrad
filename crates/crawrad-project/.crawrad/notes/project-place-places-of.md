---
id: project-place-places-of
kind: doc
target_file: src/project_place.rs
line_hint: 39
author: 
created: 
title: "Places::of"
tags: []
signature: "pub fn of(&self, file: &Path) -> (Option<PathBuf>, Option<PathBuf>)"
---

The package of `file`, and the folder of the project around it.

Both are `None` for a file in no package.

# Examples

```rust
use crawrad_project::project_place::Places;
use std::path::Path;

// A loose text file is in no package.
assert_eq!(Places::default().of(Path::new("notes.txt")), (None, None));
```
