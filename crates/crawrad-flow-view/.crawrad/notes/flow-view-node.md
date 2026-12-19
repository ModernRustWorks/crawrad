---
id: flow-view-node
kind: doc
target_file: src/lib.rs
line_hint: 21
author: 
created: 
title: "FlowNode"
tags: []
signature: "pub struct FlowNode"
---

Visual box for one scene on the flow canvas.

# Examples

```rust
use crawrad_flow_view::FlowNode;

let node = FlowNode { title: "Title".to_string(), start: true, ..Default::default() };
assert!(node.start);
```
