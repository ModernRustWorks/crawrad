---
id: gutter-diff-hunks
kind: doc
target_file: src/gutter.rs
line_hint: 118
author: 
created: 
title: "Diff::hunks"
tags: []
signature: "pub fn hunks (& self) -> & [Hunk]"
---

Every **hunk**, in the order the lines come.

# Examples

```rust
use crawrad_vcs::gutter::Diff;

assert_eq!(Diff::between("a\n", "a\nb\n").hunks().len(), 1);
```
