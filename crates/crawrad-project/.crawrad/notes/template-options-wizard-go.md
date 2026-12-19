---
id: template-options-wizard-go
kind: doc
target_file: src/template_options.rs
line_hint: 76
author: 
created: 
title: "Wizard::go"
tags: []
signature: "pub fn go (& mut self , step : usize)"
---

Moves the wizard to `step`, ignoring out-of-range indices.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, Wizard};

const CHOICES: &[OptionChoice] = &[OptionChoice { value: "a", label: "A" }];
const OPTS: &[TemplateOption] = &[
    TemplateOption { id: "one", label: "One", question: "One?", teaches: "T1.", choices: CHOICES, default: "a" },
    TemplateOption { id: "two", label: "Two", question: "Two?", teaches: "T2.", choices: CHOICES, default: "a" },
];
let mut wiz = Wizard::new(OPTS, &Answers::new());
wiz.go(1);
assert_eq!(wiz.step(), 1);
```
