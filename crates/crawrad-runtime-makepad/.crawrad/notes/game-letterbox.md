---
id: game-letterbox
kind: doc
target_file: src/game.rs
line_hint: 193
author: 
created: 
title: "letterbox"
tags: []
signature: "pub fn letterbox(view_w: f64, view_h: f64) -> (f64, f64, f64)"
---

Computes `(offset_x, offset_y, scale)` for an 800x600 field.

# Examples

```rust
use crawrad_runtime_makepad::game::letterbox;

assert_eq!(letterbox(1600.0, 600.0), (400.0, 0.0, 1.0));
```
