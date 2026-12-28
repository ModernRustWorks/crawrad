---
id: field-edit
kind: doc
target_file: src/field.rs
line_hint: 44
author: 
created: 
title: "FieldEdit"
tags: []
signature: "pub enum FieldEdit"
---

What the field asks for; the host applies it.

# Examples

```rust
use crawrad_flow_view::FieldEdit;

assert_ne!(FieldEdit::Remove(0), FieldEdit::Select(Some(0)));
```
