---
id: template-options-answers
kind: doc
target_file: src/template_options.rs
line_hint: 26
author: 
created: 
title: "Answers"
tags: []
signature: "pub type Answers = BTreeMap < String , String >"
---

Resolved or user-supplied map of template option id to chosen value.

# Examples

```rust
use crawrad_project::template_options::Answers;

let mut answers = Answers::new();
answers.insert("players".to_string(), "computer".to_string());
assert_eq!(answers.get("players").map(String::as_str), Some("computer"));
```
