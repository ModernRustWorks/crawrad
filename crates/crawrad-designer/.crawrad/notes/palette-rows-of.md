---
id: palette-rows-of
kind: doc
target_file: src/palette.rs
line_hint: 147
author: 
created: 
title: "rows_of"
tags: []
signature: "pub fn rows_of(group: &'static str, items: &[(&'static str, &'static str)], filter: &str) -> Vec<Row>"
---

The rows of a Toolbox that is not of components, from `(class, label)`.

# Examples

```rust
use crawrad_designer::palette::{Row, rows_of};

let rows = rows_of("Scene", &[("Shape", "Box")], "");
assert_eq!(rows[1].text(), "Box");
assert_eq!(rows_of("Scene", &[("Shape", "Box")], "text"), [Row::Empty]);
```
