---
id: source-control-commit-way-at
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::commit_way_at"
tags: []
signature: "pub fn commit_way_at (& mut self , at : usize) -> Result < String , String >"
---

Commits the way the menu row at that index names.

# Errors

As `commit_by`, and with nothing to say when the index is past the menu
-- a row that is not there was not pressed.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
