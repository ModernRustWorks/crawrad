---
id: template-options-wizard-backward
kind: doc
target_file: src/template_options.rs
line_hint: 105
author: 
created: 
title: "Wizard::backward"
tags: []
signature: "pub fn backward (& mut self) -> bool"
---

Moves back one step, returning `false` when already on step 0.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, Wizard};

const CHOICES: &[OptionChoice] = &[OptionChoice { value: "a", label: "A" }];
const OPTS: &[TemplateOption] = &[
    TemplateOption { id: "one", label: "One", question: "One?", teaches: "T1.", choices: CHOICES, default: "a" },
    TemplateOption { id: "two", label: "Two", question: "Two?", teaches: "T2.", choices: CHOICES, default: "a" },
];
let mut wiz = Wizard::new(OPTS, &Answers::new());
assert!(!wiz.backward());
wiz.forward();
assert!(wiz.backward());
```
