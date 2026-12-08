---
id: source-control-refresh
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::refresh"
tags: []
signature: "pub fn refresh (& mut self) -> Result < () , String >"
---

Asks git again, keeping the message, the folds and the folder.

The selection is pulled back inside the list when the list shrank, so a
refresh cannot leave it pointing past the end.

# Errors

When git could not be run or answered with an error.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
