---
id: template-options-wizard-choose
kind: doc
target_file: src/template_options.rs
line_hint: 84
author: 
created: 
title: "Wizard::choose"
tags: []
signature: "pub fn choose (& mut self , choice : usize)"
---

Selects `choice` on the current step, ignoring out-of-range indices.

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
let mut wiz = Wizard::new(OPTS, &Answers::new());
wiz.choose(1);
assert_eq!(wiz.answers()["mode"], "b");
```
