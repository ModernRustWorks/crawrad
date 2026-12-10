---
id: gutter-hunk-covers
kind: doc
target_file: src/gutter.rs
line_hint: 61
author: 
created: 
title: "Hunk::covers"
tags: []
signature: "pub fn covers (& self , line : usize) -> bool"
---

Whether this hunk **covers a given working line**, one-based.

Always false for a [`Change::Removed`] hunk: it covers no line, and a
caller asking "what do I paint on line 12" must not get it.

# Examples

```rust
use crawrad_vcs::gutter::Diff;

let diff = Diff::between("a\nd\n", "a\nb\nc\nd\n");
assert!(diff.hunks()[0].covers(2));
assert!(!diff.hunks()[0].covers(4));
```
