---
id: flow-doc-edit
kind: doc
target_file: src/flow_doc.rs
line_hint: 55
author: 
created: 
title: "FlowDoc::edit"
tags: []
signature: "pub fn edit(& mut self , e : FlowEdit) -> Result < Option < (PathBuf , Option < String >) > , String >"
---

Applies a canvas `FlowEdit`; a wired event answers the file to open.

# Errors

Returns an error if the index is out of range or the underlying edit fails.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_flow_view::FlowEdit;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let target = doc.edit(FlowEdit::AddScene).unwrap();
assert!(target.is_none());
```
