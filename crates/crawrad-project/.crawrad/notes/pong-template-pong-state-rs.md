---
id: pong-template-pong-state-rs
kind: doc
target_file: src/pong_template.rs
line_hint: 455
author: 
created: 
title: "pong_state_rs"
tags: []
signature: "pub fn pong_state_rs () -> String"
---

Returns `src/game/state.rs` for the Pong template.

# Examples

```rust
use crawrad_project::pong_template::pong_state_rs;

let code = pong_state_rs();
assert!(code.contains("pub struct State"));
```
