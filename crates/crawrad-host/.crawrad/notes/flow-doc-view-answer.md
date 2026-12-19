---
id: flow-doc-view-answer
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "view_answer"
tags: []
signature: "pub fn view_answer(doc: Option<&FlowDoc>) -> serde_json::Value"
---

What `view.get_flow` answers: the open flow, or how to open one.

# Examples

```rust
use crawrad_host::flow_doc::{view_answer, NO_FLOW_OPEN};

let answer = view_answer(None);
assert_eq!(answer["open"], false);
assert_eq!(answer["hint"], NO_FLOW_OPEN);
```
