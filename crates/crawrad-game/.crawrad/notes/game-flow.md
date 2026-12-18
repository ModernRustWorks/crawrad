---
id: game-flow
kind: doc
target_file: src/flow.rs
line_hint: 16
author: 
created: 
title: "Flow"
tags: []
signature: "pub struct Flow"
---

Top-level `.crawflow` game definition.

# Examples

```rust
use crawrad_game::Flow;

let flow = Flow {
    version: 1,
    start: "Title".to_string(),
    scenes: Vec::new(),
    transitions: Vec::new(),
};
assert_eq!(flow.version, 1);
```
