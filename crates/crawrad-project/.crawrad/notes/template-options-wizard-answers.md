---
id: template-options-wizard-answers
kind: doc
target_file: src/template_options.rs
line_hint: 116
author: 
created: 
title: "Wizard::answers"
tags: []
signature: "pub fn answers (& self) -> & Answers"
---

Returns the resolved answers map accumulated by the wizard.

# Examples

```rust
use crawrad_project::template_options::{Answers, Wizard};

let wiz = Wizard::new(&[], &Answers::new());
assert!(wiz.answers().is_empty());
```
