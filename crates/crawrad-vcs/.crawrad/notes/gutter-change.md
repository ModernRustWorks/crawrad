---
id: gutter-change
kind: doc
target_file: src/gutter.rs
line_hint: 31
author: 
created: 
title: "Change"
tags: []
signature: "pub enum Change"
---

What the **gutter paints on a line**, against the committed version.

# Examples

```rust
use crawrad_vcs::gutter::{Change, Diff};

let diff = Diff::between("one\ntwo\n", "one\nTWO\n");
assert_eq!(diff.change_at(2), Some(Change::Changed));
```
