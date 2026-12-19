---
id: project-template-no-framework-note
kind: doc
target_file: src/project_template.rs
line_hint: 255
author: 
created: 
title: "no_framework_note"
tags: []
signature: "pub fn no_framework_note (def : & TemplateDef) -> & 'static str"
---

What the New Project dialog says in place of the framework list.

A template without a framework choice either has no window at all
(console, library) or draws its window with Makepad only (the game).

# Examples

```rust
use crawrad_project::project_template::{TEMPLATES, no_framework_note, template_index};

let game = &TEMPLATES[template_index("game_app").unwrap()];
assert!(no_framework_note(game).starts_with("Makepad only"));
let console = &TEMPLATES[template_index("console_app").unwrap()];
assert!(no_framework_note(console).contains("no window"));
```
