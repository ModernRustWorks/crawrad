---
id: game-visual
kind: doc
target_file: src/flow.rs
line_hint: 93
author: 
created: 
title: "Visual"
tags: []
signature: "pub enum Visual"
---

How an entity is drawn on the playfield.

# Examples

```rust
use crawrad_game::Visual;

let v = Visual::Box { color: "#ffffff".to_string() };
assert!(matches!(v, Visual::Box { .. }));
```
