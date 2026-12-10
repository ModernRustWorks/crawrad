---
id: gutter-diff-between
kind: doc
target_file: src/gutter.rs
line_hint: 74
author: 
created: 
title: "Diff::between"
tags: []
signature: "pub fn between (committed : & str , working : & str) -> Diff"
---

**Compares** the committed text with the working one.

A `Replace` from the diff becomes one [`Change::Changed`] hunk over the
working lines, however many committed lines it replaced. Splitting it
into a change plus a removal would invent a boundary the algorithm
never chose, and the gutter has nowhere to draw the difference.

# Examples

```rust
use crawrad_vcs::gutter::{Change, Diff};

let diff = Diff::between("one\ntwo\nthree\n", "one\nTWO\nthree\n");
assert_eq!(diff.hunks().len(), 1);
assert_eq!(diff.hunks()[0].change, Change::Changed);
```
