---
id: gutter-diff-change-at
kind: doc
target_file: src/gutter.rs
line_hint: 128
author: 
created: 
title: "Diff::change_at"
tags: []
signature: "pub fn change_at (& self , line : usize) -> Option < Change >"
---

What to **paint on one working line**, one-based, or nothing.

Never [`Change::Removed`]: removed text covers no line. Ask
[`Diff::removed_above`] for that.

# Examples

```rust
use crawrad_vcs::gutter::{Change, Diff};

let diff = Diff::between("a\nc\n", "a\nb\nc\n");
assert_eq!(diff.change_at(2), Some(Change::Added));
assert_eq!(diff.change_at(1), None);
```
