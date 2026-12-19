---
id: template-options-wizard-is-last
kind: doc
target_file: src/template_options.rs
line_hint: 70
author: 
created: 
title: "Wizard::is_last"
tags: []
signature: "pub fn is_last (& self) -> bool"
---

Returns whether the wizard is currently on the last step.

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
let wiz = Wizard::new(OPTS, &Answers::new());
assert!(wiz.is_last());
```
