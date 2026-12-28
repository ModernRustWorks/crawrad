---
id: field-dragged
kind: doc
target_file: src/field.rs
line_hint: 83
author: 
created: 
title: "dragged"
tags: []
signature: "pub fn dragged(rect: FlowRect, grab: Grab, by: (f64, f64), step: f64) -> FlowRect"
---

`rect` after the mouse went `by`, its moved edges on the grid.

The grid has a line each `step`; 0 is no grid.

# Examples

```rust
use crawrad_flow_view::{FlowRect, Grab, dragged};

let rect = FlowRect { x: 10.0, y: 10.0, w: 40.0, h: 40.0 };
let moved = dragged(rect, Grab::Whole, (13.0, 0.0), 10.0);
assert_eq!((moved.x, moved.y), (20.0, 10.0));
```
