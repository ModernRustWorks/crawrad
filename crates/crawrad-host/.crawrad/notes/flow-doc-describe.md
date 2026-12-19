---
id: flow-doc-describe
kind: doc
target_file: src/flow_doc.rs
line_hint: 58
author: 
created: 
title: "FlowDoc::describe"
tags: []
signature: "pub fn describe(&self) -> serde_json::Value"
---

Returns a JSON summary of the open flow for MCP `view.get_flow`.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let summary = doc.describe();
assert!(summary.get("scenes").is_some());
```
