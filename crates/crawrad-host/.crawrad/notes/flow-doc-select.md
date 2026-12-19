---
id: flow-doc-select
kind: doc
target_file: src/flow_doc.rs
line_hint: 42
author: 
created: 
title: "FlowDoc::select"
tags: []
signature: "pub fn select(&mut self, i: usize)"
---

Selects scene `i` if it is in range; ignores out-of-range indices.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let mut doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
doc.select(0);
```
