---
id: pong-template-pong-flow
kind: doc
target_file: src/pong_template.rs
line_hint: 100
author: 
created: 
title: "pong_flow"
tags: []
signature: "pub fn pong_flow (answers : & Answers) -> Flow"
---

Builds the `.crawflow` scene graph for Pong from resolved `answers`.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::pong_template::{pong_flow};
use crawrad_project::template_options::{Answers, resolve_answers};

let answers = resolve_answers(TEMPLATES.iter().find(|t| t.id == "game_pong").unwrap().options, &Answers::new()).unwrap();
let flow = pong_flow(&answers);
assert_eq!(flow.start, "Title");
```
