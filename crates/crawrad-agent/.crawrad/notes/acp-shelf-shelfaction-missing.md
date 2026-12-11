---
id: acp-shelf-shelfaction-missing
kind: doc
target_file: src/acp_shelf.rs
line_hint: 49
author: 
created: 
title: "missing"
tags: []
signature: "pub fn missing (self) -> Option < & 'static str >"
---

Says what is missing, in full, or nothing when nothing is.

# Examples

```rust
use crawrad_agent::acp_shelf::ShelfAction;

assert!(ShelfAction::Needs("npx").missing().unwrap().contains("nodejs.org"));
assert_eq!(ShelfAction::Install.missing(), None);
```
