---
id: adapter-portadb-bridge-field-type-from-portadb
kind: doc
target_file: src/adapter/portadb_bridge.rs
line_hint: 16
author: 
created: 
title: "field_type_from_portadb"
tags: []
signature: "pub fn field_type_from_portadb (data_type : DataType) -> FieldType"
---

Maps `portadb`'s in-process type into the field contract. Total.

A free function, not `FieldType::from_portadb`: [`FieldType`] lives in
`crawrad-ir`, so Rust's orphan rule forbids an inherent `impl` for it here.
That constraint produced the better shape — `FieldType::from_probe_kind`
reads the same vocabulary as it crosses the process boundary from
`crawrad-dbprobe`, so the two entry points share one type system instead of
growing a second set of names.

`Real` maps to [`FieldType::Float`] and deliberately **not** to
[`FieldType::Decimal`]: a SQLite `REAL` is an `f64`, and calling it a
decimal would promise an exactness the backend does not have. Money is why
that distinction is kept.

# Examples

```rust
use crawrad_binding::{field_type_from_portadb, FieldType};
use portadb::DataType;

assert_eq!(field_type_from_portadb(DataType::Real), FieldType::Float);
assert_eq!(field_type_from_portadb(DataType::Blob), FieldType::Bytes);
```
