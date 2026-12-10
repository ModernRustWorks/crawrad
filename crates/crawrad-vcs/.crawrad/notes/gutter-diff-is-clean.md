---
id: gutter-diff-is-clean
kind: doc
target_file: src/gutter.rs
line_hint: 123
author: 
created: 
title: "Diff::is_clean"
tags: []
signature: "pub fn is_clean (& self) -> bool"
---

Whether the file **matches its last commit**, line for line.

# Examples

```rust
use crawrad_vcs::gutter::Diff;

assert!(Diff::between("a\n", "a\n").is_clean());
assert!(!Diff::between("a\n", "b\n").is_clean());
```
