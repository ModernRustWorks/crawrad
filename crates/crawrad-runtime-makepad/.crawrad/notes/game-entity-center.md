---
id: game-entity-center
kind: doc
target_file: src/game.rs
line_hint: 80
author: 
created: 
title: "Entity::center"
tags: []
signature: "pub fn center(&self) -> (f64, f64)"
---

Returns the center `(x, y)` of this entity.

# Examples

```rust
use crawrad_runtime_makepad::game::{Entity, Look};
use makepad_widgets::vec4;

let e = Entity { x: 10.0, y: 20.0, w: 20.0, h: 40.0, visible: true, look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)) };
assert_eq!(e.center(), (20.0, 40.0));
```
