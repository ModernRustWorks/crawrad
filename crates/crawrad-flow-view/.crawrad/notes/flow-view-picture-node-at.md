---
id: flow-view-picture-node-at
kind: doc
target_file: src/lib.rs
line_hint: 62
author: 
created: 
title: "FlowPicture::node_at"
tags: []
signature: "pub fn node_at(& self , x : f64 , y : f64) -> Option < usize >"
---

Returns the topmost node index under `(x, y)` in canvas coordinates.

# Examples

```rust
use crawrad_flow_view::FlowPicture;

let pic = FlowPicture::default();
assert_eq!(pic.node_at(0.0, 0.0), None);
```
