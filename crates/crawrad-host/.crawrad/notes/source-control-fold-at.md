---
id: source-control-fold-at
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::fold_at"
tags: []
signature: "pub fn fold_at (& mut self , at : usize)"
---

Folds the heading at that line, if it is one.

A click on a file row is not a fold, and the model says so rather than
the view having to know which rows are headings.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
