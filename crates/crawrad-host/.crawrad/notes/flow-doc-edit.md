---
id: flow-doc-edit
kind: doc
target_file: src/flow_doc.rs
line_hint: 55
author: 
created: 
title: "FlowDoc::edit"
tags: []
signature: "pub fn edit(& mut self , e : FlowEdit) -> Result < () , String >"
---

Applies a widget `FlowEdit` to the document and persists it to disk.

# Errors

Returns an error if the scene index is out of range or the underlying edit fails.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_flow_view::FlowEdit;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let _ = doc.edit(FlowEdit::AddScene);
```
