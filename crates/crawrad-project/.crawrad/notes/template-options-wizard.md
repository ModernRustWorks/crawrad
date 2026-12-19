---
id: template-options-wizard
kind: doc
target_file: src/template_options.rs
line_hint: 28
author: 
created: 
title: "Wizard"
tags: []
signature: "pub struct Wizard"
---

Interactive step-by-step state for a template's [`TemplateOption`] wizard.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, Wizard};

const CHOICES: &[OptionChoice] = &[
    OptionChoice { value: "a", label: "A" },
    OptionChoice { value: "b", label: "B" },
];
const OPTS: &[TemplateOption] = &[TemplateOption {
    id: "mode",
    label: "Mode",
    question: "Which mode?",
    teaches: "Explains mode.",
    choices: CHOICES,
    default: "a",
}];
let wiz = Wizard::new(OPTS, &Answers::new());
assert_eq!(wiz.step(), 0);
```
