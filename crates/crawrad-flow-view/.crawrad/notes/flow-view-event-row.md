---
id: flow-view-event-row
kind: doc
target_file: src/lib.rs
line_hint: 38
author: 
created: 
title: "FlowEventRow"
tags: []
signature: "pub struct FlowEventRow"
---

One row in the right-hand scene events list.

# Examples

```rust
use crawrad_flow_view::FlowEventRow;

let row = FlowEventRow { label: "OnEnter".to_string(), handler: Some("enter".to_string()) };
assert_eq!(row.handler.as_deref(), Some("enter"));
```
