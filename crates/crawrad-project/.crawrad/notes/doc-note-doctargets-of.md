---
id: doc-note-doctargets-of
kind: doc
target_file: src/doc_note.rs
line_hint: 68
author: 
created: 
title: "of"
tags: []
signature: "pub fn of (source : & 'a str) -> Self"
---

Scans a source once, finding every item in it and the lines that document it.

# Examples

```rust
use crawrad_project::doc_note::DocTargets;

let targets = DocTargets::of("pub fn hello() {}");
assert_eq!(targets.at(0).map(|t| t.name), Some("hello".to_string()));
```
