---
id: field-fieldtype-from-portadb
kind: doc
target_file: src/field.rs
line_hint: 153
author: 
created: 
title: "FieldType::from_portadb"
tags: []
signature: "pub fn from_portadb (data_type : portadb :: DataType) -> Self"
---

Maps `portadb`'s backend type into ours. Total: none maps to nothing.

The epic's open question — *what happens to a column whose backend type
maps to nothing* — has no case today. The asymmetry runs the other way;
[`FieldType::has_portadb_source`] records it.

`Real` maps to [`FieldType::Float`] and deliberately **not** to
[`FieldType::Decimal`]: a SQLite `REAL` is an `f64`, and calling it a
decimal would promise an exactness the backend does not have. Money is
why that distinction is kept.

# Examples

```rust
use crawrad_binding::FieldType;
use portadb::DataType;

assert_eq!(FieldType::from_portadb(DataType::Real), FieldType::Float);
assert_eq!(FieldType::from_portadb(DataType::Blob), FieldType::Bytes);
```
