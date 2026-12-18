---
id: game-look
kind: doc
target_file: src/game.rs
line_hint: 38
author: 
created: 
title: "Look"
tags: []
signature: "pub enum Look"
---

Visual appearance of a game entity.

# Examples

```rust
use crawrad_runtime_makepad::game::Look;
use makepad_widgets::vec4;

let box_look = Look::Box(vec4(1.0, 1.0, 1.0, 1.0));
assert!(matches!(box_look, Look::Box(_)));
```
