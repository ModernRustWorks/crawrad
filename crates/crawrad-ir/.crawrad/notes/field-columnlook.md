---
id: field-columnlook
kind: doc
target_file: src/field.rs
line_hint: 215
author: 
created: 
title: "ColumnLook"
tags: []
signature: "pub struct ColumnLook"
---

The one home for how the designer presents a column of a given type.

It carries what "add all fields" sets on a new grid column, and it exists
because the knowledge was in two places with different widths. The
designer's "add all fields" matched three type names exactly; the runtime's
`type_category` matched nine spellings by substring. They agreed only because
`portadb::DataType` has five variants and the probe is the only thing that
produces a name.

# Examples

```rust
use crawrad_ir::field::{ColumnLook, FieldType};

assert!(FieldType::Integer.column_look().right_aligned);
assert_eq!(FieldType::Text.column_look(), ColumnLook::PLAIN);
```
