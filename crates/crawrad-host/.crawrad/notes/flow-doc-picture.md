---
id: flow-doc-picture
kind: doc
target_file: src/flow_doc.rs
line_hint: 36
author: 
created: 
title: "FlowDoc::picture"
tags: []
signature: "pub fn picture(&self) -> FlowPicture"
---

Computes the layout picture for the current selection.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let pic = doc.picture();
assert_eq!(pic.nodes.len(), doc.flow.scenes.len());
```
