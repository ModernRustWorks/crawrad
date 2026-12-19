---
id: game-emit
kind: doc
target_file: src/emit.rs
line_hint: 24
author: 
created: 
title: "emit"
tags: []
signature: "pub fn emit(flow: &Flow, crate_name: &str) -> Result<Vec<Arquivo>, Vec<Problem>>"
---

Emits all generated and user files for a `.crawflow` game.

# Examples

```rust
use crawrad_game::{Flow, Scene, emit};

let flow = Flow {
    version: 1,
    start: "Title".to_string(),
    scenes: vec![Scene {
        name: "Title".to_string(),
        entities: Vec::new(),
        on_enter: None,
        on_update: None,
        on_exit: None,
        on_key: Vec::new(),
        on_collide: Vec::new(),
        at: None,
    }],
    transitions: Vec::new(),
};
assert!(emit(&flow, "demo").is_ok());
```

# Errors

Returns the problems that `validate` reports as errors; warnings alone do not refuse.
