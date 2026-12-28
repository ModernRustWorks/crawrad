---
id: field-piece-at
kind: doc
target_file: src/field.rs
line_hint: 59
author: 
created: 
title: "FieldPicture::piece_at"
tags: []
signature: "pub fn piece_at(&self, x: f64, y: f64) -> Option<usize>"
---

The piece in front under a point of the field.

# Examples

```rust
use crawrad_flow_view::FieldPicture;

assert_eq!(FieldPicture::default().piece_at(10.0, 10.0), None);
```
