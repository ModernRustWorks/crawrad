---
id: game-sketch-rect
kind: doc
target_file: src/game.rs
line_hint: 177
author: 
created: 
title: "Sketch::rect"
tags: []
signature: "pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Vec4)"
---

Appends a solid rectangle shape to the frame sketch.

# Examples

```rust
use crawrad_runtime_makepad::game::{Look, Sketch};
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.rect(10.0, 20.0, 30.0, 40.0, vec4(1.0, 0.0, 0.0, 1.0));
assert!(matches!(sketch.shapes()[0].look, Look::Box(_)));
```
