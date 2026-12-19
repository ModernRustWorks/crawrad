---
id: pong-template-pong-game-over-rs
kind: doc
target_file: src/pong_template.rs
line_hint: 420
author: 
created: 
title: "pong_game_over_rs"
tags: []
signature: "pub fn pong_game_over_rs (answers : & Answers) -> String"
---

Generates `src/game/game_over.rs` for Pong from resolved `answers`.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::pong_template::{pong_game_over_rs};
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_pong").unwrap().options, &Answers::new()).unwrap();
let code = pong_game_over_rs(&answers);
assert!(code.contains("pub fn game_over_enter("));
```
