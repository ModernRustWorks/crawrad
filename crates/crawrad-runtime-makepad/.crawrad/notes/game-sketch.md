---
id: game-sketch
kind: doc
target_file: src/game.rs
line_hint: 158
author: 
created: 
title: "Sketch"
tags: []
signature: "pub struct Sketch"
---

Per-frame transient shapes drawn behind declared scene entities.

# Examples

```rust
use crawrad_runtime_makepad::game::Sketch;
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.rect(0.0, 0.0, 100.0, 50.0, vec4(1.0, 1.0, 1.0, 1.0));
assert_eq!(sketch.shapes().len(), 1);
```
