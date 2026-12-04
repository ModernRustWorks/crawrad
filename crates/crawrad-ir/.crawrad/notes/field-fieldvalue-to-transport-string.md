---
id: field-fieldvalue-to-transport-string
kind: doc
target_file: src/field.rs
line_hint: 224
author: 
created: 
title: "FieldValue::to_transport_string"
tags: []
signature: "pub fn to_transport_string (& self) -> String"
---

Renders the value into the string transport stage 1 still carries.

`DataRecord` and `Observable<String>` are unchanged in this stage, so
the typed model sits alongside them rather than replacing them.

Null renders as the empty string, which is lossy **and has to be**: the
transport has no third state between `""` and a value. The round trip is
closed by [`FieldDescriptor::parse`], which consults `nullable` to
decide what `""` means for that field — not by this method.

`Bytes` is lower-case hex, which round-trips exactly and needs no
dependency.

# Examples

```rust
use crawrad_ir::field::FieldValue;

assert_eq!(FieldValue::Bytes(vec![0x0f, 0xa0]).to_transport_string(), "0fa0");
assert_eq!(FieldValue::Null.to_transport_string(), "");
```
