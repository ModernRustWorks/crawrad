---
id: field-fielddescriptor-not-null
kind: doc
target_file: src/field.rs
line_hint: 268
author: 
created: 
title: "FieldDescriptor::not_null"
tags: []
signature: "pub fn not_null (mut self) -> Self"
---

Marks the field as rejecting NULL.

# Examples

```rust
use crawrad_ir::field::{FieldDescriptor, FieldType};

let id = FieldDescriptor::new("id", FieldType::Integer).not_null();
assert!(!id.nullable);
```
