---
id: template-options-resolve-answers
kind: doc
target_file: src/template_options.rs
line_hint: 44
author: 
created: 
title: "resolve_answers"
tags: []
signature: "pub fn resolve_answers (options : & [TemplateOption] , given : & Answers) -> Result < Answers , String >"
---

Validates `given` against `options` and fills missing entries with defaults.

# Errors

Returns an error if a template has no options and `given` is non-empty, if
an option id is unknown, or if a chosen value is not in `choices`.

# Examples

```rust
use crawrad_project::template_options::{Answers, OptionChoice, TemplateOption, resolve_answers};

const CHOICES: &[OptionChoice] = &[
    OptionChoice { value: "two", label: "Two" },
    OptionChoice { value: "computer", label: "Computer" },
];
let opts = [TemplateOption {
    id: "players",
    label: "Players",
    question: "Who plays?",
    teaches: "Input handling.",
    choices: CHOICES,
    default: "two",
}];
let resolved = resolve_answers(&opts, &Answers::new()).unwrap();
assert_eq!(resolved["players"], "two");
```
