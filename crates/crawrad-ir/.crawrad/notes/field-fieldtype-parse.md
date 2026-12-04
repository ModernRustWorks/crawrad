---
id: field-fieldtype-parse
kind: doc
target_file: src/field.rs
line_hint: 114
author: 
created: 
title: "FieldType::parse"
tags: []
signature: "pub fn parse (self , text : & str) -> Result < FieldValue , String >"
---

Reads a transport string into a typed value of this type.

This is the conversion seam, and deliberately **not** `ValueConverter`.
That trait is indexed by generics, so `convert_back` cannot know which
type to parse into; here the target is a run-time [`FieldType`] value. A
generic converter cannot express that, so conversion lives on the type.

`Decimal`, `Date`, `Time` and `Timestamp` are validated, not merely
stored: a [`FieldValue::Date`] that exists is a real calendar date.

# Errors

Returns why the text is not a value of this type: a malformed number, a
date that is not on the calendar, a clock out of range, an odd number of
hex digits. The message carries the detail, never a bare "invalid".

# Examples

```rust
use crawrad_ir::field::{FieldType, FieldValue};

assert_eq!(FieldType::Integer.parse("42"), Ok(FieldValue::Integer(42)));
assert!(FieldType::Date.parse("2026-02-30").is_err());
assert!(FieldType::Date.parse("2024-02-29").is_ok());
```
