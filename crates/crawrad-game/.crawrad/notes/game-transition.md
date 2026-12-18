---
id: game-transition
kind: doc
target_file: src/flow.rs
line_hint: 127
author: 
created: 
title: "Transition"
tags: []
signature: "pub struct Transition"
---

A transition between two scenes.

# Examples

```rust
use crawrad_game::{Key, Transition, Trigger};

let tr = Transition {
    from: "Title".to_string(),
    to: "Playing".to_string(),
    trigger: Trigger::Key(Key::Space),
};
assert_eq!(tr.to, "Playing");
```
