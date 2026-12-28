---
id: field-view-action
kind: doc
target_file: src/field_view.rs
line_hint: 77
author: 
created: 
title: "FieldViewAction"
tags: []
signature: "pub enum FieldViewAction"
---

What the person did on a [`CrawradFieldView`].

# Examples

```rust
use crawrad_flow_view::FieldEdit;
use crawrad_runtime_makepad::field_view::FieldViewAction;

assert_ne!(FieldViewAction::Zoomed, FieldViewAction::Edit(FieldEdit::Close));
```
