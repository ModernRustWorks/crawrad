---
id: game-entity-set
kind: doc
target_file: src/entity.rs
line_hint: 1
author: 
created: 
title: "set_entity"
tags: []
signature: "pub fn set_entity(flow : & mut Flow , scene : & str , name : & str , piece : Entity) -> Result < () , String >"
---

Puts `piece` in the place of `name`; a new name is followed by `on_collide`.

It keeps its place in the drawing order.

# Errors

Returns an error if the scene or the piece does not exist, the name is taken or not
`snake_case`, the size is not above zero, the color is not `#rrggbb` or `#rrggbbaa`, or a piece that a
collision names would stop colliding.

# Examples

```rust
use crawrad_game::{Entity, Flow, Rect, Visual, add_entity, add_scene, set_entity};

let mut flow = Flow { version: 1, start: "Title".into(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
let piece = Entity {
    name: String::new(),
    rect: Rect { x: 10.0, y: 20.0, w: 80.0, h: 40.0 },
    visual: Visual::Box { color: "#ff8800".into() },
    collides: false,
};
add_entity(&mut flow, "Title", piece.clone()).unwrap();
let ball = Entity { name: "ball".into(), ..piece };
set_entity(&mut flow, "Title", "box1", ball).unwrap();
assert_eq!(flow.scenes[0].entities[0].name, "ball");
```
