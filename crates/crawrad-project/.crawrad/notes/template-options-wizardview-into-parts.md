---
id: template-options-wizardview-into-parts
kind: doc
target_file: src/template_options.rs
line_hint: 1
author: 
created: 
title: "WizardView::into_parts"
tags: []
signature: "pub fn into_parts (self) -> WizardParts"
---

The view as the plain tuple the dialog's wizard widget draws.

# Examples

```rust
use crawrad_project::project_template::TEMPLATES;
use crawrad_project::template_options::{Answers, Wizard};

let pong = TEMPLATES.iter().find(|t| t.id == "game_pong").unwrap();
let (steps, step_line, _, choices, _) = Wizard::new(pong.options, &Answers::new()).view().into_parts();
assert_eq!(steps.len(), 3);
assert_eq!(step_line, "Step 1 of 3");
assert_eq!(choices.len(), 2);
```
