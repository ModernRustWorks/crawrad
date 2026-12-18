---
id: game-validate
kind: doc
target_file: src/validate.rs
line_hint: 119
author: 
created: 
title: "validate"
tags: []
signature: "pub fn validate(flow: &Flow) -> Vec<Problem>"
---

Validates a `Flow` and returns all errors and warnings.

# Examples

```rust
use crawrad_game::{Flow, Problem, validate};

let flow = Flow {
    version: 1,
    start: String::new(),
    scenes: Vec::new(),
    transitions: Vec::new(),
};
assert!(validate(&flow).contains(&Problem::MissingStart));
```
