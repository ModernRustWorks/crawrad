---
id: game-sketch-text
kind: doc
target_file: src/game.rs
line_hint: 183
author: 
created: 
title: "Sketch::text"
tags: []
signature: "pub fn text(&mut self, x: f64, y: f64, text: impl Into<String>, size: f64, color: Vec4)"
---

Appends a text label shape to the frame sketch.

# Examples

```rust
use crawrad_runtime_makepad::game::{Look, Sketch};
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.text(10.0, 20.0, "LAP 1", 24.0, vec4(1.0, 1.0, 1.0, 1.0));
assert!(matches!(sketch.shapes()[0].look, Look::Text { .. }));
```
