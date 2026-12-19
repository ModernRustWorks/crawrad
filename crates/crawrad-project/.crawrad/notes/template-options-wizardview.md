---
id: template-options-wizardview
kind: doc
target_file: src/template_options.rs
line_hint: 36
author: 
created: 
title: "WizardView"
tags: []
signature: "pub struct WizardView"
---

Snapshot of the current [`Wizard`] state for rendering the UI.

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
assert_eq!(view.step_line, "Step 1 of 1");
```
