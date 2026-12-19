---
id: flow-view-rect-contains
kind: doc
target_file: src/lib.rs
line_hint: 55
author: 
created: 
title: "FlowRect::contains"
tags: []
signature: "pub fn contains(& self , x : f64 , y : f64) -> bool"
---

Returns `true` when `(x, y)` lies inside the rectangle.

# Examples

```rust
use crawrad_flow_view::FlowRect;

let rect = FlowRect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 };
assert!(rect.contains(5.0, 5.0));
```
