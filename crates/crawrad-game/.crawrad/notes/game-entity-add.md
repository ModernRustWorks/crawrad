---
id: game-entity-add
kind: doc
target_file: src/entity.rs
line_hint: 1
author: 
created: 
title: "add_entity"
tags: []
signature: "pub fn add_entity(flow : & mut Flow , scene : & str , mut piece : Entity) -> Result < String , String >"
---

Adds `piece` to `scene`; an empty name takes the first free `boxN` or `textN`.

The piece goes in front of the others. Answers the name it was given.

# Errors

Returns an error if `scene` does not exist, or if the piece breaks a rule of [`set_entity`].

# Examples

```rust
use crawrad_game::{Entity, Flow, Rect, Visual, add_entity, add_scene};

let mut flow = Flow { version: 1, start: "Title".into(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
let piece = Entity {
    name: String::new(),
    rect: Rect { x: 10.0, y: 20.0, w: 80.0, h: 40.0 },
    visual: Visual::Box { color: "#ff8800".into() },
    collides: false,
};
assert_eq!(add_entity(&mut flow, "Title", piece).unwrap(), "box1");
```
