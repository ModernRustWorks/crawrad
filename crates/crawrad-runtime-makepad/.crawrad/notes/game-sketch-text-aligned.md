---
id: game-sketch-text-aligned
kind: doc
target_file: src/game.rs
line_hint: 236
author: 
created: 
title: "Sketch::text_aligned"
tags: []
signature: "pub fn text_aligned(&mut self, (x, y): (f64, f64), align: f64, text: impl Into<String>, size: f64, color: Vec4)"
---

Appends a text label whose middle, or end, is at `x`.

`align` is how much of its width goes before `x`: `0.5` is its middle and `1.0` its end. The width is measured with the font it is written in, so a score that grows stays centred.

# Examples

```rust
use crawrad_runtime_makepad::game::{Look, Sketch};
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.text_aligned((400.0, 200.0), 0.5, "PAUSED", 32.0, vec4(1.0, 1.0, 1.0, 1.0));
assert!(matches!(sketch.shapes()[0].look, Look::AlignedText { align, .. } if align == 0.5));
```
