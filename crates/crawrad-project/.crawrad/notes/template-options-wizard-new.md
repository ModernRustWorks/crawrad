---
id: template-options-wizard-new
kind: doc
target_file: src/template_options.rs
line_hint: 46
author: 
created: 
title: "Wizard::new"
tags: []
signature: "pub fn new (options : & 'static [TemplateOption] , answers : & Answers) -> Self"
---

Creates a wizard at step 0, resolving `answers` against `options`.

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
assert_eq!(wiz.answers()["mode"], "a");
```
