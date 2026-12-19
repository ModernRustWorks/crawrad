---
id: game-entity-quad
kind: doc
target_file: src/game.rs
line_hint: 120
author: 
created: 
title: "Entity::quad"
tags: []
signature: "pub fn quad(corners: [(f64, f64); 4], color: Vec4) -> Entity"
---

Creates a visible quad entity whose bounding box encloses `corners`.

# Examples

```rust
use crawrad_runtime_makepad::game::Entity;
use makepad_widgets::vec4;

let q = Entity::quad([(10.0, 20.0), (50.0, 20.0), (60.0, 40.0), (0.0, 40.0)], vec4(1.0, 1.0, 1.0, 1.0));
assert_eq!((q.x, q.y, q.w, q.h), (0.0, 20.0, 60.0, 20.0));
```
