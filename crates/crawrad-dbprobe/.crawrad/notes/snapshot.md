---
id: snapshot
kind: doc
target_file: src/lib.rs
line_hint: 39
author: 
created: 
title: "snapshot"
tags: []
signature: "pub fn snapshot (url : & str) -> Result < portadb_core :: schema_snapshot :: SchemaSnapshot , String >"
---

Every table and column of the database at `url`, as a `SchemaSnapshot`.

Each table's columns come in their declared order, and the snapshot's dialect
follows the url's scheme (`sqlite`, `postgres`, `mysql`). A database with no
table gives an empty snapshot, not an error.

# Errors

The url is empty, names a SQLite file that does not exist (the probe never
creates a database in the user's project), or the database cannot be read.

# Examples

```no_run
match crawrad_dbprobe::snapshot("sqlite://shop.db") {
    Ok(snapshot) => println!("{} tables", snapshot.tables.len()),
    Err(err) => eprintln!("{err}"),
}
```
