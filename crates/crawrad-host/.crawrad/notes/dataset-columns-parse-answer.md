---
id: dataset-columns-parse-answer
kind: doc
target_file: src/dataset_columns.rs
line_hint: 216
author: 
created: 
title: "parse_answer"
tags: []
signature: "pub fn parse_answer (text : & str) -> Answer"
---

Reads the probe's answer and joins its vocabulary to the field contract.

`crawrad-dbprobe` is a separate executable beside the IDE, so what crosses is
JSON: `{"columns": [...], "kinds": [...], "nullable": [...]}`, or
`{"error": "..."}`. `FieldType::from_probe_kind` is the single place those kind
names become a type.

Two cases fall back to `FieldType::Text`, and the direction is why it is safe:
`kinds` missing altogether (an older probe binary beside a newer IDE, which
really happens because they ship as separate files), and a kind name this
contract does not cover. **Weakening a claim is safe; strengthening it is
not.** `Text` says less structure than the column has, costing the Inspector a
detail; claiming more — a real as a decimal — would promise a precision the
database does not have. A missing `nullable` reads as nullable for the same
reason.

# Examples

```rust
use crawrad_host::dataset_columns::parse_answer;
use crawrad_ir::field::FieldType;

let fields = parse_answer(
    r#"{"columns":["id","price"],"kinds":["INTEGER","REAL"],"nullable":[false,true]}"#,
)
.expect("a well-formed answer");

assert_eq!(fields[0].name, "id");
assert_eq!(fields[0].field_type, FieldType::Integer);
assert!(!fields[0].nullable);

// REAL is an f64, so it arrives as Float and never as Decimal.
assert_eq!(fields[1].field_type, FieldType::Float);
```

# Errors

Returns the probe's own `error` when it reported one, or that it gave no
answer at all.
