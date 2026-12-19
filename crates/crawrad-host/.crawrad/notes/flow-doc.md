---
id: flow-doc
kind: doc
target_file: src/flow_doc.rs
line_hint: 10
author: 
created: 
title: "FlowDoc"
tags: []
signature: "pub struct FlowDoc"
---

Open `.crawflow` document with its current scene selection.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let _doc = FlowDoc::open(Path::new("game.crawflow"));
```
