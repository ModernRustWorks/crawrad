---
id: explorer-model-plain-lines
kind: doc
target_file: src/explorer_model.rs
line_hint: 122
author: 
created: 
title: "plain_lines"
tags: []
signature: "pub fn plain_lines (member : & Path) -> Vec < Line >"
---

Lists a member's files when no generation plan says who owns them.

A library crate, or a form crate whose form is not the open one: the
Explorer still shows its files (#409). `Cargo.toml`, `build.rs` and every
`.rs` under `src/`, `tests/`, `examples/` and `benches/`, subfolders
included, sorted by path. A `*.designer.rs` is the generator's; every other
file is the user's. A folder with none of them gives an empty list, and the
Explorer says "No form here yet." in its place.

# Examples

```rust
use crawrad_project::explorer_model::plain_lines;

let lines = plain_lines(std::path::Path::new("no/such/member"));
assert!(lines.is_empty());
```
