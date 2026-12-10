---
id: blame-blame-commits
kind: doc
target_file: src/blame.rs
line_hint: 126
author: 
created: 
title: "Blame::commits"
tags: []
signature: "pub fn commits (& self) -> usize"
---

How many **distinct commits touch the file**, the uncommitted lines
not counted.

# Examples

```rust
use crawrad_vcs::blame::Blame;

assert_eq!(Blame::parse("").commits(), 0);
```
