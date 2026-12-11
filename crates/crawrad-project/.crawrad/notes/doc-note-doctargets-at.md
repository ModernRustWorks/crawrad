---
id: doc-note-doctargets-at
kind: doc
target_file: src/doc_note.rs
line_hint: 82
author: 
created: 
title: "at"
tags: []
signature: "pub fn at (& self , cursor_line : usize) -> Option < DocTarget >"
---

Gives the item a note on that line documents, or nothing.

# Examples

```rust
use crawrad_project::doc_note::DocTargets;

let targets = DocTargets::of("/// Greets.\npub fn hello() {}");
assert_eq!(targets.at(0).map(|t| t.name), Some("hello".to_string()));
assert!(DocTargets::of("let x = 1;").at(0).is_none());
```
