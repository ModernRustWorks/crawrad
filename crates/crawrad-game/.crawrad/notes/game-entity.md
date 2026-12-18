---
id: game-entity
kind: doc
target_file: src/flow.rs
line_hint: 65
author: 
created: 
title: "Entity"
tags: []
signature: "pub struct Entity"
---

An entity in a scene, positioned in an 800x600 playfield.

# Examples

```rust
use crawrad_game::{Entity, Rect, Visual};

let entity = Entity {
    name: "ball".to_string(),
    rect: Rect { x: 0.0, y: 0.0, w: 16.0, h: 16.0 },
    visual: Visual::Box { color: "#ffffff".to_string() },
    collides: true,
};
assert!(entity.collides);
```
