---
id: field-grab
kind: doc
target_file: src/field.rs
line_hint: 72
author: 
created: 
title: "Grab"
tags: []
signature: "pub enum Grab"
---

What the mouse holds of a piece.

# Examples

```rust
use crawrad_flow_view::Grab;

assert_ne!(Grab::Whole, Grab::Handle(0));
```
