---
id: flow-field-picture
kind: doc
target_file: src/flow_field.rs
line_hint: 27
author: 
created: 
title: "FlowDoc::field"
tags: []
signature: "pub fn field(&self) -> Option<FieldPicture>"
---

The open scene with its pieces; `None` while the flow is what is shown.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
assert!(doc.field().is_none(), "the flow is what is shown first");
doc.open_field(0).unwrap();
```
