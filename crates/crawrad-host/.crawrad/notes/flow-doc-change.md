---
id: flow-doc-change
kind: doc
target_file: src/flow_doc.rs
line_hint: 39
author: 
created: 
title: "FlowDoc::change"
tags: []
signature: "pub fn change<T>(& mut self , f : impl FnOnce(& mut Flow) -> Result < T , String >) -> Result < T , String >"
---

Applies `f` to a copy, writes the file and keeps the old flow for undo.

# Errors

Returns an error if `f` refuses or writing the `.crawflow` file fails, leaving state unchanged.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let _ = doc.change(|flow| crawrad_game::add_scene(flow, None));
```
