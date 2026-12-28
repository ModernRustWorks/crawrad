---
id: game-sketch-quad
kind: doc
target_file: src/game.rs
line_hint: 171
author: 
created: 
title: "Sketch::quad"
tags: []
signature: "pub fn quad(&mut self, corners: [(f64, f64); 4], color: Vec4)"
---

Appends a convex quad shape to the frame sketch.

# Examples

```rust
use crawrad_runtime_makepad::game::{Look, Sketch};
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.quad([(0.0, 0.0), (10.0, 0.0), (12.0, 8.0), (-2.0, 8.0)], vec4(0.5, 0.5, 0.5, 1.0));
assert!(matches!(sketch.shapes()[0].look, Look::Quad { .. }));
```
