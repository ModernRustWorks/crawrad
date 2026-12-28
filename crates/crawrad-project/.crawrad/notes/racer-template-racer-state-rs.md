---
id: racer-template-racer-state-rs
kind: doc
target_file: src/racer_template.rs
line_hint: 645
author: 
created: 
title: "racer_state_rs"
tags: []
signature: "pub fn racer_state_rs () -> String"
---

Returns `src/game/state.rs` for the Road Racer template.

# Examples

```rust
use crawrad_project::racer_template::racer_state_rs;

let code = racer_state_rs();
assert!(code.contains("pub struct State"));
```
