---
id: game-scene
kind: doc
target_file: src/flow.rs
line_hint: 43
author: 
created: 
title: "Scene"
tags: []
signature: "pub struct Scene"
---

A single game scene with entities and lifecycle handlers.

# Examples

```rust
use crawrad_game::Scene;

let scene = Scene {
    name: "Title".to_string(),
    entities: Vec::new(),
    on_enter: None,
    on_update: None,
    on_exit: None,
    on_key: Vec::new(),
    on_collide: Vec::new(),
    at: None,
};
assert_eq!(scene.name, "Title");
```
