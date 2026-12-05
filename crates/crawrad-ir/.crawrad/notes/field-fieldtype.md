---
id: field-fieldtype
kind: doc
target_file: src/field.rs
line_hint: 37
author: 
created: 
title: "FieldType"
tags: []
signature: "pub enum FieldType"
---

The dataset's own field type. Closed, and it names no backend.

In the classic RAD IDE a dataset takes each field's type from the database;
ours cannot, because the dataset is abstract. So this enum is **ours** and
every backend maps INTO it — that is what makes the dataset abstract rather than a
Firebird in disguise.

The set is wider than any backend's on purpose. `portadb`, the only backend
today, offers the SQLite storage classes, so [`FieldType::Memo`],
[`FieldType::Decimal`], [`FieldType::Date`], [`FieldType::Time`] and
[`FieldType::Timestamp`] can only come from the designer.

# Examples

```rust
use crawrad_ir::field::FieldType;

assert_eq!(FieldType::ALL.len(), 10);
assert!(!FieldType::Decimal.has_probe_source());
```
