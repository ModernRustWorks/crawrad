---
id: flow-field-selected-piece
kind: doc
target_file: src/flow_field.rs
line_hint: 38
author: 
created: 
title: "FlowDoc::selected_piece"
tags: []
signature: "pub fn selected_piece(&self) -> Option<&Entity>"
---

The selected piece of the open scene.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
doc.open_field(0).unwrap();
assert!(doc.selected_piece().is_none());
```
