---
id: flow-view-picture-port-at
kind: doc
target_file: src/lib.rs
line_hint: 135
author: 
created: 
title: "FlowPicture::port_at"
tags: []
signature: "pub fn port_at(& self , x : f64 , y : f64) -> Option < usize >"
---

The node whose port is within `PORT_RADIUS + 3.0` of `(x, y)`, topmost first.

# Examples

```rust
use crawrad_flow_view::{FlowNode, FlowPicture, FlowRect};

let pic = FlowPicture {
    nodes: vec![FlowNode { rect: FlowRect { x: 0.0, y: 0.0, w: 100.0, h: 40.0 }, ..Default::default() }],
    ..Default::default()
};
assert_eq!(pic.port_at(100.0, 20.0), Some(0));
```
