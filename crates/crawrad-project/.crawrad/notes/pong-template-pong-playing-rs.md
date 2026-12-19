---
id: pong-template-pong-playing-rs
kind: doc
target_file: src/pong_template.rs
line_hint: 280
author: 
created: 
title: "pong_playing_rs"
tags: []
signature: "pub fn pong_playing_rs (answers : & Answers) -> String"
---

Generates `src/game/playing.rs` for Pong from resolved `answers`.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::pong_template::{pong_playing_rs};
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_pong").unwrap().options, &Answers::new()).unwrap();
let code = pong_playing_rs(&answers);
assert!(code.contains("const WIN_SCORE: u32 = 5;"));
```
