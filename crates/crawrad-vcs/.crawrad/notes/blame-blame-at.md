---
id: blame-blame-at
kind: doc
target_file: src/blame.rs
line_hint: 109
author: 
created: 
title: "Blame::at"
tags: []
signature: "pub fn at (& self , line : usize) -> Option < & Commit >"
---

The **commit a line belongs to**, one-based, or nothing.

Nothing means one of two things, and [`Blame::is_uncommitted`] tells
them apart: the line is not committed yet, or the blame never covered
it.

# Examples

```rust
use crawrad_vcs::blame::Blame;

let blame = Blame::parse("");
assert!(blame.at(1).is_none());
```
