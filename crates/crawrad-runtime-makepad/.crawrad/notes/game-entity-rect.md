---
id: game-entity-rect
kind: doc
target_file: src/game.rs
line_hint: 145
author: 
created: 
title: "Entity::rect"
tags: []
signature: "pub fn rect(x: f64, y: f64, w: f64, h: f64, color: Vec4) -> Entity"
---

Creates a visible solid-colored rectangle entity.

# Examples

```rust
use crawrad_runtime_makepad::game::{Entity, Look};
use makepad_widgets::vec4;

let r = Entity::rect(10.0, 20.0, 30.0, 40.0, vec4(1.0, 0.0, 0.0, 1.0));
assert!(r.visible);
assert!(matches!(r.look, Look::Box(_)));
```
