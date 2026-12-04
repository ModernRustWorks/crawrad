---
id: field-fielddescriptor-parse
kind: doc
target_file: src/field.rs
line_hint: 274
author: 
created: 
title: "FieldDescriptor::parse"
tags: []
signature: "pub fn parse (& self , text : & str) -> Result < FieldValue , String >"
---

Reads a transport string back into a typed value, honouring `nullable`.

The empty string is where `nullable` earns its place: on a nullable
field it is [`FieldValue::Null`], and on a `NOT NULL` field it is parsed
like any other text — so `""` on a `NOT NULL` integer is the error it
should be, instead of a silent null.

# Errors

Returns the parse failure, prefixed with the field's name, so a
record-wide conversion says *which* field refused the text. An empty
string on a `NOT NULL` field is one of these errors, deliberately.

# Examples

```rust
use crawrad_ir::field::{FieldDescriptor, FieldType, FieldValue};

let maybe = FieldDescriptor::new("qty", FieldType::Integer);
assert_eq!(maybe.parse(""), Ok(FieldValue::Null));

let required = FieldDescriptor::new("qty", FieldType::Integer).not_null();
assert!(required.parse("").is_err());
```
