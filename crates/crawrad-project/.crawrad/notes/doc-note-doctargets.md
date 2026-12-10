---
id: doc-note-doctargets
kind: doc
target_file: src/doc_note.rs
line_hint: 59
author: 
created: 
title: "DocTargets"
tags: []
signature: "pub struct DocTargets < 'a >"
---

Holds one source scanned once, so many lines of it can be asked about cheaply.

# Examples

```rust
use crawrad_project::doc_note::DocTargets;

let targets = DocTargets::of("pub fn hello() {}\npub fn bye() {}");
assert_eq!(targets.at(1).map(|t| t.name), Some("bye".to_string()));
```
