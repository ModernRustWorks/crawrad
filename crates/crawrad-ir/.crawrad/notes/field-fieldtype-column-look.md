---
id: field-fieldtype-column-look
kind: doc
target_file: src/field.rs
line_hint: 126
author: 
created: 
title: "FieldType::column_look"
tags: []
signature: "pub fn column_look (self) -> ColumnLook"
---

How the designer should present a column of this type.

The match is exhaustive on purpose: a type added to [`FieldType`] stops this
compiling until somebody says how it looks, instead of silently falling
through to plain text the way the old string match did.

# Examples

```rust
use crawrad_ir::field::FieldType;

assert_eq!(FieldType::Float.column_look().display_format, Some("#,##0.00"));
assert_eq!(FieldType::Integer.column_look().width, Some(70));
assert!(FieldType::Boolean.column_look().check_box);
```
