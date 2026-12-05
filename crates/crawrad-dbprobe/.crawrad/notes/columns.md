---
id: columns
kind: doc
target_file: src/lib.rs
line_hint: 6
author: 
created: 
title: "columns"
tags: []
signature: "pub fn columns (url : & str , table : & str) -> Result < Schema , String >"
---

Reads a table's schema: each column's name, kind name and nullability.

The kind crosses as a **string**, in the same vocabulary [`kind_name`] prints on
the sample path, because this program is a separate executable beside the IDE
and shares none of the IDE's types. `crawrad_ir::field::FieldType::from_probe_kind`
is where that vocabulary becomes a type, once, on the other side.

Nullability is read from the table, not assumed. One SQLite quirk is worth
knowing: an `INTEGER PRIMARY KEY` is an alias for the rowid and accepts NULL to
auto-assign one, so the table really does declare it nullable.

# Examples

```rust
use crawrad_dbprobe::columns;

let res = columns("", "users");
assert!(res.is_err());
```

# Errors

Returns an error string if the URL or table is empty, the database file is
missing, the table does not exist, or inspection fails.
