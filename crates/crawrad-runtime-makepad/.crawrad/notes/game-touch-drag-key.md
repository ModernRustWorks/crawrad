---
id: game-touch-drag-key
kind: doc
target_file: src/game.rs
line_hint: 223
author: 
created: 
title: "touch_drag_key"
tags: []
signature: "pub fn touch_drag_key(x: f64, dy: f64, view_w: f64) -> Option<Key>"
---

Maps a touch drag delta to `W/S` or `Up/Down`.

# Examples

```rust
use crawrad_runtime_makepad::game::{Key, touch_drag_key};

assert_eq!(touch_drag_key(100.0, -5.0, 800.0), Some(Key::W));
```
