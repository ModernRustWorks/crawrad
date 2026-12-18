---
id: game-runtime-entity
kind: doc
target_file: src/game.rs
line_hint: 52
author: 
created: 
title: "Entity"
tags: []
signature: "pub struct Entity"
---

A runtime entity drawn on the 800x600 logical playfield.

# Examples

```rust
use crawrad_runtime_makepad::game::{Entity, Look};
use makepad_widgets::vec4;

let e = Entity {
    x: 0.0,
    y: 0.0,
    w: 10.0,
    h: 10.0,
    visible: true,
    look: Look::Box(vec4(1.0, 1.0, 1.0, 1.0)),
};
assert_eq!(e.center(), (5.0, 5.0));
```
