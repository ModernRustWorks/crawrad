---
id: field-fieldvalue-is-null
kind: doc
target_file: src/field.rs
line_hint: 219
author: 
created: 
title: "FieldValue::is_null"
tags: []
signature: "pub fn is_null (& self) -> bool"
---

Whether the field holds NULL.

# Examples

```rust
use crawrad_ir::field::FieldValue;

assert!(FieldValue::Null.is_null());
assert!(!FieldValue::Text(String::new()).is_null());
```
