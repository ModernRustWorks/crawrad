---
id: template-options-wizard-forward
kind: doc
target_file: src/template_options.rs
line_hint: 94
author: 
created: 
title: "Wizard::forward"
tags: []
signature: "pub fn forward (& mut self) -> bool"
---

Advances to the next step, returning `false` on the last step.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, Wizard};

const CHOICES: &[OptionChoice] = &[OptionChoice { value: "a", label: "A" }];
const OPTS: &[TemplateOption] = &[
    TemplateOption { id: "one", label: "One", question: "One?", teaches: "T1.", choices: CHOICES, default: "a" },
    TemplateOption { id: "two", label: "Two", question: "Two?", teaches: "T2.", choices: CHOICES, default: "a" },
];
let mut wiz = Wizard::new(OPTS, &Answers::new());
assert!(wiz.forward());
assert!(!wiz.forward());
```
