---
id: game-picture
kind: doc
target_file: src/picture.rs
line_hint: 26
author: 
created: 
title: "picture"
tags: []
signature: "pub fn picture(flow: &Flow, selected: Option<usize>) -> FlowPicture"
---

Computes the 2D node-and-arrow layout and event list for a `Flow`.

# Examples

```rust
use crawrad_game::{Flow, picture};

let flow = Flow {
    version: 1,
    start: "Title".to_string(),
    scenes: Vec::new(),
    transitions: Vec::new(),
};
assert!(picture(&flow, None).nodes.is_empty());
```
