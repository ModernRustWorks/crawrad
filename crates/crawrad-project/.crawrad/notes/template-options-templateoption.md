---
id: template-options-templateoption
kind: doc
target_file: src/template_options.rs
line_hint: 16
author: 
created: 
title: "TemplateOption"
tags: []
signature: "pub struct TemplateOption"
---

A template question that teaches a concept and shapes generated files.

# Examples

```rust
use crawrad_project::template_options::{OptionChoice, TemplateOption};

const CHOICES: &[OptionChoice] = &[
    OptionChoice { value: "slow", label: "Slow" },
    OptionChoice { value: "fast", label: "Fast" },
];
let opt = TemplateOption {
    id: "speed",
    label: "Speed",
    question: "How fast?",
    teaches: "Controls movement speed.",
    choices: CHOICES,
    default: "slow",
};
assert_eq!(opt.default, "slow");
```
