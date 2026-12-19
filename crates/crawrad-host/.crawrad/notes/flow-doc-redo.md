---
id: flow-doc-redo
kind: doc
target_file: src/flow_doc.rs
line_hint: 105
author: 
created: 
title: "FlowDoc::redo"
tags: []
signature: "pub fn redo(& mut self) -> Result < bool , String >"
---

Redoes the most recently undone change and writes it to disk.

# Errors

Returns an error if writing the `.crawflow` file fails.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let _ = doc.redo();
```
