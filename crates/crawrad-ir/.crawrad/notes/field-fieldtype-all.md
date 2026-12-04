---
id: field-fieldtype-all
kind: doc
target_file: src/field.rs
line_hint: 68
author: 
created: 
title: "FieldType::ALL"
tags: []
signature: "pub const ALL : [FieldType ; 10] = [FieldType :: Text , FieldType :: Memo , FieldType :: Integer , FieldType :: Float , FieldType :: Decimal , FieldType :: Boolean , FieldType :: Date , FieldType :: Time , FieldType :: Timestamp , FieldType :: Bytes ,]"
---

Every variant, so a guard can iterate the type system.

A list somebody has to remember to update is what this avoids.

# Examples

```rust
use crawrad_ir::field::FieldType;

assert!(FieldType::ALL.contains(&FieldType::Decimal));
```
