---
id: racer-template-racer-flow
kind: doc
target_file: src/racer_template.rs
line_hint: 70
author: 
created: 
title: "racer_flow"
tags: []
signature: "pub fn racer_flow (answers : & Answers) -> Flow"
---

Builds the `.crawflow` scene graph for Road Racer from resolved `answers`.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::racer_template::racer_flow;
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_racer").unwrap().options, &Answers::new()).unwrap();
let flow = racer_flow(&answers);
assert_eq!(flow.start, "Title");
```
