---
id: field-fielddescriptor
kind: doc
target_file: src/field.rs
line_hint: 241
author: 
created: 
title: "FieldDescriptor"
tags: []
signature: "pub struct FieldDescriptor"
---

What the dataset knows about one field.

Its name, its [`FieldType`], and whether it admits NULL.

`nullable` is here in stage 1 because `portadb`'s `ColumnDef` already
carries it, so it is backend reality being mirrored rather than a property
being invented. `DisplayLabel`, mask, format and `required` belong to the
Inspector stage and are deliberately absent — the struct leaves room for
them without guessing them now.

# Examples

```rust
use crawrad_ir::field::{FieldDescriptor, FieldType};

let price = FieldDescriptor::new("price", FieldType::Decimal).not_null();
assert_eq!(price.field_type, FieldType::Decimal);
assert!(!price.nullable);
```
