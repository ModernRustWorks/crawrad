---
id: flow-field-open
kind: doc
target_file: src/flow_field.rs
line_hint: 15
author: 
created: 
title: "FlowDoc::open_field"
tags: []
signature: "pub fn open_field(&mut self, i: usize) -> Result<(), String>"
---

Opens the scene `i`, to show and edit what is in it.

# Errors
Returns an error if there is no such scene.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
doc.open_field(0).unwrap();
assert!(doc.field().is_some());
```
