---
id: game-trigger
kind: doc
target_file: src/flow.rs
line_hint: 138
author: 
created: 
title: "Trigger"
tags: []
signature: "pub enum Trigger"
---

What causes a `Transition` to fire.

# Examples

```rust
use crawrad_game::Trigger;

let t = Trigger::Timer(3.0);
assert!(matches!(t, Trigger::Timer(_)));
```
