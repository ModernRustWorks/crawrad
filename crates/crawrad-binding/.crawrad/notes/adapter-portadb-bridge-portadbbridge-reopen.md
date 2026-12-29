---
id: adapter-portadb-bridge-portadbbridge-reopen
kind: doc
target_file: src/adapter/portadb_bridge.rs
line_hint: 97
author: 
created: 
title: "PortaDbBridge::reopen"
tags: []
signature: "pub fn reopen (current : Option < & DatasetAdapter > , url : & str , table : & str , sql : & str , filter : & str , order_by : & str , params : & portadb :: NamedParams ,) -> Result < DatasetAdapter , String >"
---

Reads the rows of a dataset, the first time or again, standing on the same row.

The rows are those of `table` when there is one, which can be edited, else those
of the query `sql`, whose `:names` take their values from `params`. `current` is
the adapter the program has now, `None` the first time.

# Errors

The record of `current` is being changed (reading again would lose what was
typed), there is neither a table nor a query, or the database refuses.

A table shows the rows of `filter`, in the order of `order_by`: SQL without `WHERE`
and `ORDER BY`, either one empty for none. It is edited all the same.

# Examples

```rust
use crawrad_binding::PortaDbBridge;

let none = portadb::NamedParams::new();
assert!(PortaDbBridge::reopen(None, "sqlite:a.db", "", "", "", "", &none).is_err());
```
