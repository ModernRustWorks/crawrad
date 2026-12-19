---
id: template-options-wizard-step
kind: doc
target_file: src/template_options.rs
line_hint: 64
author: 
created: 
title: "Wizard::step"
tags: []
signature: "pub fn step (& self) -> usize"
---

Returns the zero-based index of the current wizard step.

# Examples

```rust
use crawrad_project::template_options::{Answers, Wizard};

let wiz = Wizard::new(&[], &Answers::new());
assert_eq!(wiz.step(), 0);
```
