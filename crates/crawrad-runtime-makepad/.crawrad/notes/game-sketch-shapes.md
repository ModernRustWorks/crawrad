---
id: game-sketch-shapes
kind: doc
target_file: src/game.rs
line_hint: 200
author: 
created: 
title: "Sketch::shapes"
tags: []
signature: "pub fn shapes(&self) -> &[Entity]"
---

Returns the queued shapes in draw order from back to front.

# Examples

```rust
use crawrad_runtime_makepad::game::Sketch;
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.rect(0.0, 0.0, 10.0, 10.0, vec4(1.0, 0.0, 0.0, 1.0));
assert_eq!(sketch.shapes().len(), 1);
```
