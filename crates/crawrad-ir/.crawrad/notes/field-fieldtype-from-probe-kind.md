---
id: field-fieldtype-from-probe-kind
kind: doc
target_file: src/field.rs
line_hint: 166
author: 
created: 
title: "FieldType::from_probe_kind"
tags: []
signature: "pub fn from_probe_kind (kind : & str) -> Option < FieldType >"
---

Reads the kind name `crawrad-dbprobe` prints for a column.

The probe runs out of process — the IDE has no database driver on
purpose — so what crosses the boundary is a string. This is where that
vocabulary joins the type system, and it is the only place it does, so a
second set of type names cannot grow beside this enum.

Matching ignores case. `None` means the probe named something this
contract does not cover, which a caller must decide about rather than
quietly treat as text.

# Examples

```rust
use crawrad_ir::field::FieldType;

assert_eq!(FieldType::from_probe_kind("INTEGER"), Some(FieldType::Integer));
assert_eq!(FieldType::from_probe_kind("real"), Some(FieldType::Float));
assert_eq!(FieldType::from_probe_kind("GEOGRAPHY"), None);
```
