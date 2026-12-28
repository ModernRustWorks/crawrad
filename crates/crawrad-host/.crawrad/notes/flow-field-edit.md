---
id: flow-field-edit
kind: doc
target_file: src/flow_field.rs
line_hint: 47
author: 
created: 
title: "FlowDoc::edit_field"
tags: []
signature: "pub fn edit_field(&mut self, edit: FieldEdit) -> Result<(), String>"
---

Applies what the field asked; a refusal leaves everything as it was.

# Errors
Returns an error if no scene is open, the piece is not there or the edit is refused.

# Examples

```rust,no_run
use crawrad_flow_view::FieldEdit;
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
doc.open_field(0).unwrap();
doc.edit_field(FieldEdit::Add("box".into(), 40.0, 60.0)).unwrap();
```
