---
id: field-picture
kind: doc
target_file: src/field.rs
line_hint: 35
author: 
created: 
title: "FieldPicture"
tags: []
signature: "pub struct FieldPicture"
---

The scene that is open, with its pieces from the one behind to the one in front.

# Examples

```rust
use crawrad_flow_view::FieldPicture;

assert!(FieldPicture::default().pieces.is_empty());
```
