---
id: racer-template-racer-finish-rs
kind: doc
target_file: src/racer_template.rs
line_hint: 625
author: 
created: 
title: "racer_finish_rs"
tags: []
signature: "pub fn racer_finish_rs (_answers : & Answers) -> String"
---

Generates `src/game/finish.rs` for Road Racer.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::racer_template::racer_finish_rs;
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_racer").unwrap().options, &Answers::new()).unwrap();
let code = racer_finish_rs(&answers);
assert!(code.contains("pub fn finish_enter("));
```
