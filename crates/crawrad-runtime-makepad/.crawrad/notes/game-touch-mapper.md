---
id: game-touch-mapper
kind: doc
target_file: src/game.rs
line_hint: 238
author: 
created: 
title: "TouchMapper"
tags: []
signature: "pub struct TouchMapper"
---

Pure single-finger touch tracker for `GameView`.

# Examples

```rust
use crawrad_runtime_makepad::game::{Key, TouchMapper};
use makepad_widgets::dvec2;

let mut tm = TouchMapper::default();
tm.down(1, dvec2(10.0, 10.0));
assert_eq!(tm.up(1), Some(Key::Space));
```
