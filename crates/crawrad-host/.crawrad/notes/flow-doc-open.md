---
id: flow-doc-open
kind: doc
target_file: src/flow_doc.rs
line_hint: 20
author: 
created: 
title: "FlowDoc::open"
tags: []
signature: "pub fn open(path: &Path) -> Result<Self, String>"
---

Reads and parses a `.crawflow` file, selecting the start scene if present.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
assert!(doc.selected.is_some());
```

# Errors

Returns a message naming `path` when reading or JSON parsing fails.
