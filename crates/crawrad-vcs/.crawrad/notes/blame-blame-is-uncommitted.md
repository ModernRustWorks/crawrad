---
id: blame-blame-is-uncommitted
kind: doc
target_file: src/blame.rs
line_hint: 115
author: 
created: 
title: "Blame::is_uncommitted"
tags: []
signature: "pub fn is_uncommitted (& self , line : usize) -> bool"
---

Whether a line is **not committed yet**, one-based.

git blames such a line on forty zeroes. A line outside the blame is
not uncommitted, it is unknown, and this says false for it.

# Examples

```rust
use crawrad_vcs::blame::Blame;

assert!(!Blame::parse("").is_uncommitted(1));
```
