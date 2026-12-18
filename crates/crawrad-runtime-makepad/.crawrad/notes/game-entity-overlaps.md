---
id: game-entity-overlaps
kind: doc
target_file: src/game.rs
line_hint: 70
author: 
created: 
title: "Entity::overlaps"
tags: []
signature: "pub fn overlaps(&self, other: &Entity) -> bool"
---

Returns true when both entities are visible and overlap.

# Examples

```rust
use crawrad_runtime_makepad::game::{Entity, Look};
use makepad_widgets::vec4;

let a = Entity { x: 0.0, y: 0.0, w: 10.0, h: 10.0, visible: true, look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)) };
let b = Entity { x: 5.0, y: 5.0, w: 10.0, h: 10.0, visible: true, look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)) };
assert!(a.overlaps(&b));
```
