---
id: workspace-project-entry
kind: doc
target_file: src/workspace.rs
line_hint: 2422
author: 
created: 
title: "project_entry"
tags: []
signature: "pub fn project_entry (root : & Path) -> Option < PathBuf >"
---

Returns the entry file to open for a workspace or standalone project.

Checks the root and every member in order via `fallback_entry_file`. The first
`.crawflow` found wins; otherwise the first member's `src/main.rs` or
`src/lib.rs` is returned, and never a folder.

# Examples

```rust
use std::path::Path;
use crawrad_project::workspace::project_entry;

assert_eq!(project_entry(Path::new("non_existent_project_entry_xyz")), None);
```
