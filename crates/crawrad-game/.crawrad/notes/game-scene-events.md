---
id: game-scene-events
kind: doc
target_file: src/picture.rs
line_hint: 97
author: 
created: 
title: "scene_events"
tags: []
signature: "pub fn scene_events(flow: &Flow, scene: usize) -> Vec<FlowEventRow>"
---

Returns the ordered event rows for a scene, or empty if out of range.

# Examples

```rust
use crawrad_game::{Flow, scene_events};

let flow = Flow {
    version: 1,
    start: "Title".to_string(),
    scenes: Vec::new(),
    transitions: Vec::new(),
};
assert!(scene_events(&flow, 0).is_empty());
```
