---
id: game-touch-mapper
kind: doc
target_file: src/game.rs
line_hint: 238
author: 
created: 
title: "TouchMapper"
tags: []
signature: "pub struct TouchMapper"
---

Single-finger touch tracker: a tap is `Space`, a drag a virtual stick.

The stick holds `W/A/S/D` on the left half of the view, the arrows on the
right half; the side is fixed when the finger goes down.

# Examples

```rust
use crawrad_runtime_makepad::game::{Key, TouchMapper};
use makepad_widgets::dvec2;

let mut tm = TouchMapper::default();
tm.down(1, dvec2(10.0, 10.0), 0.0, 800.0);
assert_eq!(tm.up(1), Some(Key::Space));
```
