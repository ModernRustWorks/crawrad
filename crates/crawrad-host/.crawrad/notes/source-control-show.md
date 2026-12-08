---
id: source-control-show
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::show"
tags: []
signature: "pub fn show (& mut self , root : PathBuf , status : Status)"
---

Feeds the model a status directly, for a caller that already has one.

The lists, the headings and the blocked reasons are proved through this,
because the shapes of git's own output are proved in `crawrad-vcs`.

# Examples

```rust
// Used throughout `src/test/source_control/test.rs`.
```
