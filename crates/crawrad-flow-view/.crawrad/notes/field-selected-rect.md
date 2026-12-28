---
id: field-selected-rect
kind: doc
target_file: src/field.rs
line_hint: 65
author: 
created: 
title: "FieldPicture::selected_rect"
tags: []
signature: "pub fn selected_rect(&self) -> Option<FlowRect>"
---

Where the selected piece is.

# Examples

```rust
use crawrad_flow_view::FieldPicture;

assert_eq!(FieldPicture::default().selected_rect(), None);
```
