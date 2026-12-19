---
id: flow-doc-undo
kind: doc
target_file: src/flow_doc.rs
line_hint: 88
author: 
created: 
title: "FlowDoc::undo"
tags: []
signature: "pub fn undo(& mut self) -> Result < bool , String >"
---

Undoes the most recent change and writes the restored flow to disk.

# Errors

Returns an error if writing the `.crawflow` file fails.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let _ = doc.undo();
```
