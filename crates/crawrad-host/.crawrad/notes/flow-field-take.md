---
id: flow-field-take
kind: doc
target_file: src/flow_field.rs
line_hint: 39
author: 
created: 
title: "FlowDoc::take"
tags: []
signature: "pub fn take(&mut self, class: &str)"
---

Takes a piece of the Toolbox in hand, by the class of its row.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
doc.open_field(0).unwrap();
doc.take("Shape");
```
