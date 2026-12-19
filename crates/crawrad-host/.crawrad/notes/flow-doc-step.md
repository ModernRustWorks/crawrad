---
id: flow-doc-step
kind: doc
target_file: src/flow_doc.rs
line_hint: 140
author: 
created: 
title: "step"
tags: []
signature: "pub fn step (& mut self , undo : bool) -> Result < Option < FlowPicture > , String >"
---

Undo (`true`) or Redo, answering the new picture when something changed.

`Ok(None)` when there was nothing to undo or redo: the canvas keeps what it shows.

# Errors

Returns an error if writing the `.crawflow` file fails.

# Examples

```rust,no_run
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(std::path::Path::new("game.crawflow")).unwrap();
assert!(doc.step(true).unwrap().is_none(), "nothing was edited yet");
```
