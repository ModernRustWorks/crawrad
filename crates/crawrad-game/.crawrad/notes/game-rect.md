---
id: game-rect
kind: doc
target_file: src/flow.rs
line_hint: 79
author: 
created: 
title: "Rect"
tags: []
signature: "pub struct Rect"
---

Axis-aligned rectangle in logical playfield pixels.

# Examples

```rust
use crawrad_game::Rect;

let r = Rect { x: 10.0, y: 20.0, w: 30.0, h: 40.0 };
assert_eq!(r.w, 30.0);
```
