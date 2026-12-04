---
id: field-fielddescriptor-new
kind: doc
target_file: src/field.rs
line_hint: 259
author: 
created: 
title: "FieldDescriptor::new"
tags: []
signature: "pub fn new (name : impl Into < String > , field_type : FieldType) -> Self"
---

A descriptor that admits NULL.

Nullable is the default because it is the weaker claim: a schema that
says nothing about nullability must not be read as `NOT NULL`, which
would reject data the backend accepts. Use [`FieldDescriptor::not_null`]
for one that refuses it.

# Examples

```rust
use crawrad_ir::field::{FieldDescriptor, FieldType};

assert!(FieldDescriptor::new("price", FieldType::Decimal).nullable);
```
