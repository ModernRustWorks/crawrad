---
id: adapter-portadb-bridge-portadbbridge-migrate
kind: doc
target_file: src/adapter/portadb_bridge.rs
line_hint: 1
author: 
created: 
title: "PortaDbBridge::migrate"
tags: []
signature: "pub fn migrate (url : & str , steps : & [(& 'static str , & 'static str)]) -> Result < usize , String >"
---

Creates the tables of a program, and changes them in its next versions.

Each step is a name and its SQL. A database keeps which steps it has, so each one
runs once: call this in `OnCreate`, before the datasets open, and add new steps at
the end of the list, never changing one already delivered. All the steps missing are
applied together, or none. Returns how many were.

A SQLite file that is not there is created, with its folder.

# Errors

The folder cannot be created, the database does not open, or it refuses a step.

# Examples

```rust,no_run
use crawrad_binding::PortaDbBridge;

let steps = [
    ("contacts", "CREATE TABLE contacts (id INTEGER PRIMARY KEY, name TEXT NOT NULL)"),
    ("phone", "ALTER TABLE contacts ADD COLUMN phone TEXT"),
];
PortaDbBridge::migrate("sqlite:contacts.db", &steps)?;
# Ok::<(), String>(())
```
