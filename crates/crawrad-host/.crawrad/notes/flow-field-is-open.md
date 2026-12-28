---
id: flow-field-is-open
kind: doc
target_file: src/flow_field.rs
line_hint: 102
author: 
created: 
title: "FlowDoc::field_is_open"
tags: []
signature: "pub fn field_is_open(&self) -> bool"
---

Whether a scene is open, in the place of the flow.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
assert!(!doc.field_is_open());
```
