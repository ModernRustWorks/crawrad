---
id: blame-blame-lines
kind: doc
target_file: src/blame.rs
line_hint: 121
author: 
created: 
title: "Blame::lines"
tags: []
signature: "pub fn lines (& self) -> usize"
---

How many **lines the blame covers**.

The highest line it named, which for a whole file is its length.

# Examples

```rust
use crawrad_vcs::blame::Blame;

assert_eq!(Blame::parse("").lines(), 0);
```
