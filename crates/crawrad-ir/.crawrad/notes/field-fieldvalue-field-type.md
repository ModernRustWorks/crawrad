---
id: field-fieldvalue-field-type
kind: doc
target_file: src/field.rs
line_hint: 202
author: 
created: 
title: "FieldValue::field_type"
tags: []
signature: "pub fn field_type (& self) -> Option < FieldType >"
---

The value's type, or `None` when it is `Null`.

`Null` has no type because the value alone does not carry one; the
field's [`FieldDescriptor`] does. Asking a null which type it is is the
wrong question — ask the descriptor.

# Examples

```rust
use crawrad_ir::field::{FieldType, FieldValue};

assert_eq!(FieldValue::Integer(1).field_type(), Some(FieldType::Integer));
assert_eq!(FieldValue::Null.field_type(), None);
```
