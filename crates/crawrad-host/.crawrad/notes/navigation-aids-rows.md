---
id: navigation-aids-rows
kind: doc
target_file: src/navigation.rs
line_hint: 48
author: 
created: 
title: "Aids::rows"
tags: []
signature: "pub fn rows (& self , files : & [PathBuf]) -> Vec < String >"
---

Returns display labels for Quick Open rows based on available choices.

The rows of Quick Open: Link item…'s items, the definitions (one
per file of `files`), or the files' names, with the folder that tells apart
two of the same name.

# Examples

```rust
use crawrad_host::navigation::Aids;
use std::path::PathBuf;

let aids = Aids::default();
let files = ["src/main.rs", "one/Cargo.toml", "two/Cargo.toml"].map(PathBuf::from);
assert_eq!(aids.rows(&files), ["main.rs", "Cargo.toml  …/one", "Cargo.toml  …/two"]);
```
