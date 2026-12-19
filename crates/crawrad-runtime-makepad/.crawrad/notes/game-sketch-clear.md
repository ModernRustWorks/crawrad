---
id: game-sketch-clear
kind: doc
target_file: src/game.rs
line_hint: 165
author: 
created: 
title: "Sketch::clear"
tags: []
signature: "pub fn clear(&mut self)"
---

Removes all shapes queued for the current frame.

# Examples

```rust
use crawrad_runtime_makepad::game::Sketch;
use makepad_widgets::vec4;

let mut sketch = Sketch::default();
sketch.rect(0.0, 0.0, 10.0, 10.0, vec4(1.0, 1.0, 1.0, 1.0));
sketch.clear();
assert!(sketch.shapes().is_empty());
```
