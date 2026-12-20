---
id: source-control-tool-ready
kind: doc
target_file: src/source_control_tool.rs
line_hint: 44
author: 
created: 
title: "ready"
tags: []
signature: "pub fn ready (sc : & mut SourceControl , project : & Path) -> Result < () , String >"
---

Opens the repository for `project` or refreshes git status in place.

Both `scm.*` tools and `view.get_source_control` call this before reading
or mutating `SourceControl`, so changes made on disk after the panel last
painted are never missed.

# Errors

When the folder is in a repository and git could not be asked.

# Examples

```rust
use std::path::Path;
use crawrad_host::source_control::SourceControl;
use crawrad_host::source_control_tool::ready;

let mut sc = SourceControl::default();
assert!(ready(&mut sc, Path::new(".")).is_ok());
```
