---
id: game-entity-order
kind: doc
target_file: src/entity.rs
line_hint: 1
author: 
created: 
title: "order_entity"
tags: []
signature: "pub fn order_entity(flow : & mut Flow , scene : & str , name : & str , place : usize) -> Result < () , String >"
---

Moves `name` to `place` in the drawing order: 0 is behind everything.

A place past the end is the front.

# Errors

Returns an error if the scene or the piece does not exist.

# Examples

```rust
use crawrad_game::{Entity, Flow, Rect, Visual, add_entity, add_scene, order_entity};

let mut flow = Flow { version: 1, start: "Title".into(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
let piece = Entity {
    name: String::new(),
    rect: Rect { x: 10.0, y: 20.0, w: 80.0, h: 40.0 },
    visual: Visual::Box { color: "#ff8800".into() },
    collides: false,
};
add_entity(&mut flow, "Title", piece.clone()).unwrap();
add_entity(&mut flow, "Title", piece).unwrap();
order_entity(&mut flow, "Title", "box2", 0).unwrap();
assert_eq!(flow.scenes[0].entities[0].name, "box2");
```
