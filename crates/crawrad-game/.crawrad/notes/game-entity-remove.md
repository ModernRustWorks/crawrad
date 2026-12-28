---
id: game-entity-remove
kind: doc
target_file: src/entity.rs
line_hint: 1
author: 
created: 
title: "remove_entity"
tags: []
signature: "pub fn remove_entity(flow : & mut Flow , scene : & str , name : & str) -> Result < () , String >"
---

Takes `name` out of `scene`, with the collisions that name it.

# Errors

Returns an error if the scene or the piece does not exist.

# Examples

```rust
use crawrad_game::{Entity, Flow, Rect, Visual, add_entity, add_scene, remove_entity};

let mut flow = Flow { version: 1, start: "Title".into(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
let piece = Entity {
    name: String::new(),
    rect: Rect { x: 10.0, y: 20.0, w: 80.0, h: 40.0 },
    visual: Visual::Box { color: "#ff8800".into() },
    collides: false,
};
add_entity(&mut flow, "Title", piece).unwrap();
remove_entity(&mut flow, "Title", "box1").unwrap();
assert!(flow.scenes[0].entities.is_empty());
```
