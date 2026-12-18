---
id: game-collide-handler
kind: doc
target_file: src/flow.rs
line_hint: 116
author: 
created: 
title: "CollideHandler"
tags: []
signature: "pub struct CollideHandler"
---

Binds an overlap between two entities to a handler function.

# Examples

```rust
use crawrad_game::CollideHandler;

let ch = CollideHandler {
    a: "ball".to_string(),
    b: "paddle".to_string(),
    handler: "bounce".to_string(),
};
assert_eq!(ch.handler, "bounce");
```
