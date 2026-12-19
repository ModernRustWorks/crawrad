---
id: template-options-optionchoice
kind: doc
target_file: src/template_options.rs
line_hint: 8
author: 
created: 
title: "OptionChoice"
tags: []
signature: "pub struct OptionChoice"
---

One selectable value for a [`TemplateOption`].

# Examples

```rust
use crawrad_project::template_options::OptionChoice;

let choice = OptionChoice { value: "two", label: "Two players" };
assert_eq!(choice.value, "two");
```
