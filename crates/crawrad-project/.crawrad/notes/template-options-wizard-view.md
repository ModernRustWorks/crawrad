---
id: template-options-wizard-view
kind: doc
target_file: src/template_options.rs
line_hint: 122
author: 
created: 
title: "Wizard::view"
tags: []
signature: "pub fn view (& self) -> WizardView"
---

Builds a [`WizardView`] snapshot for the current step and answers.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, Wizard};

const CHOICES: &[OptionChoice] = &[OptionChoice { value: "a", label: "A" }];
const OPTS: &[TemplateOption] = &[TemplateOption {
    id: "mode",
    label: "Mode",
    question: "Which mode?",
    teaches: "Explains mode.",
    choices: CHOICES,
    default: "a",
}];
let view = Wizard::new(OPTS, &Answers::new()).view();
assert_eq!(view.question, "Which mode?");
```
