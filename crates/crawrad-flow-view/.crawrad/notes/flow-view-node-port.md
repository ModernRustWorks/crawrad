---
id: flow-view-node-port
kind: doc
target_file: src/lib.rs
line_hint: 81
author: 
created: 
title: "FlowNode::port"
tags: []
signature: "pub fn port(& self) -> (f64 , f64)"
---

Center of the transition port on the middle of the node's right edge.

# Examples

```rust
use crawrad_flow_view::{FlowNode, FlowRect};

let node = FlowNode { rect: FlowRect { x: 10.0, y: 20.0, w: 100.0, h: 40.0 }, ..Default::default() };
assert_eq!(node.port(), (110.0, 40.0));
```
