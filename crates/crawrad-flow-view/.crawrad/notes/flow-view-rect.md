---
id: flow-view-rect
kind: doc
target_file: src/lib.rs
line_hint: 12
author: 
created: 
title: "FlowRect"
tags: []
signature: "pub struct FlowRect"
---

Axis-aligned rectangle in flow canvas coordinates.

# Examples

```rust
use crawrad_flow_view::FlowRect;

let rect = FlowRect { x: 10.0, y: 20.0, w: 220.0, h: 64.0 };
assert_eq!(rect.w, 220.0);
```
