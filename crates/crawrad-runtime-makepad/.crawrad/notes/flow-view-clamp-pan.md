---
id: flow-view-clamp-pan
kind: doc
target_file: src/flow_view.rs
line_hint: 162
author: 
created: 
title: "clamp_pan"
tags: []
signature: "pub fn clamp_pan(pan_x: f64, pan_y: f64, extent: (f64, f64), viewport: (f64, f64)) -> (f64, f64)"
---

Clamps canvas pan offsets so the diagram never leaves the viewport.

# Examples

```rust
use crawrad_runtime_makepad::flow_view::clamp_pan;

assert_eq!(clamp_pan(0.0, 0.0, (500.0, 400.0), (800.0, 600.0)), (0.0, 0.0));
```
