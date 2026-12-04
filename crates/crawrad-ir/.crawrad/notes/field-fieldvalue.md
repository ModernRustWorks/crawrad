---
id: field-fieldvalue
kind: doc
target_file: src/field.rs
line_hint: 171
author: 
created: 
title: "FieldValue"
tags: []
signature: "pub enum FieldValue"
---

A typed field value: one variant per [`FieldType`], plus `Null`.

Null is a **variant**, not `Option<FieldValue>`, and that is measured rather
than preferred. `portadb`'s own `Value` carries `Null` as a variant, so
mirroring it keeps the conversion total. More decisively, the transport is
`BTreeMap<String, String>`, where a key can be *absent* — a genuinely
different condition from a key present and null. Under `Option<FieldValue>`
the two would collapse into one `None`, so `Option<FieldValue>` stays
reserved for "no such field in the schema".

# Examples

```rust
use crawrad_ir::field::{FieldType, FieldValue};

assert_eq!(FieldValue::Null.field_type(), None);
assert_eq!(FieldType::Integer.parse("7"), Ok(FieldValue::Integer(7)));
```
