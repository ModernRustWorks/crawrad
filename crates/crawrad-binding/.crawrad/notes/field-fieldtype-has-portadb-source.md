---
id: field-fieldtype-has-portadb-source
kind: doc
target_file: src/field.rs
line_hint: 98
author: 
created: 
title: "FieldType::has_portadb_source"
tags: []
signature: "pub fn has_portadb_source (self) -> bool"
---

Whether a probed `portadb` schema can produce this type.

This records an asymmetry worth not rediscovering. The question was
*what happens to a backend type that maps to nothing*, and the answer
is that no such case exists — [`FieldType::from_portadb`] is total. The
gap runs the other way: five of our ten types have no backend
counterpart and can only be declared by the designer.

# Examples

```rust
use crawrad_binding::FieldType;

assert!(FieldType::Integer.has_portadb_source());
assert!(!FieldType::Date.has_portadb_source());
```
