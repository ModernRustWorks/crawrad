---
id: racer-template-racer-driving-rs
kind: doc
target_file: src/racer_template.rs
line_hint: 255
author: 
created: 
title: "racer_driving_rs"
tags: []
signature: "pub fn racer_driving_rs (answers : & Answers) -> String"
---

Generates `src/game/driving.rs` for Road Racer from resolved `answers`.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::racer_template::racer_driving_rs;
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_racer").unwrap().options, &Answers::new()).unwrap();
let code = racer_driving_rs(&answers);
assert!(code.contains("const START_TIME: f64 = 60.0;"));
```
