---
id: source-control-rows
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::rows"
tags: []
signature: "pub fn rows (& self , group : Group) -> Vec < FileRow >"
---

The files in one list, in git's own order.

git orders its own output and we do not reorder it: a second order would
be a second answer about the same repository.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
