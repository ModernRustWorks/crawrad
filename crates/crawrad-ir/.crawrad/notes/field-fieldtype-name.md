---
id: field-fieldtype-name
kind: doc
target_file: src/field.rs
line_hint: 82
author: 
created: 
title: "FieldType::name"
tags: []
signature: "pub fn name (self) -> & 'static str"
---

The type's stable lower-case name, for codegen and diagnostics.

# Examples

```rust
use crawrad_ir::field::FieldType;

assert_eq!(FieldType::Timestamp.name(), "timestamp");
```
