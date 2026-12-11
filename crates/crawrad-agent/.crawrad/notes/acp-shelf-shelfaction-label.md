---
id: acp-shelf-shelfaction-label
kind: doc
target_file: src/acp_shelf.rs
line_hint: 38
author: 
created: 
title: "label"
tags: []
signature: "pub fn label (self) -> & 'static str"
---

Gives the word on the shelf button.

# Examples

```rust
use crawrad_agent::acp_shelf::ShelfAction;

assert_eq!(ShelfAction::Install.label(), "Install");
assert_eq!(ShelfAction::Uninstall.label(), "Uninstall");
assert_eq!(ShelfAction::Needs("npx").label(), "Needs Node.js");
```
