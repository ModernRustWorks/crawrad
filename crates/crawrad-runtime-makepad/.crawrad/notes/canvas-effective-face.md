---
id: canvas-effective-face
kind: doc
target_file: src/canvas.rs
line_hint: 1
author: 
created: 
title: "effective_face"
tags: []
signature: "pub fn effective_face (props : & BTreeMap < String , Value > , form : Option < & Font >) -> Face"
---

The face a control is written in, its own or the form's.

# Examples

```rust
use crawrad_ir::{Font, Value};
use crawrad_runtime_makepad::canvas::effective_face;
use crawrad_runtime_makepad::faces::Face;
use std::collections::BTreeMap;

let mut font = Font::new("Segoe UI", 12.0);
font.bold = true;
let props = BTreeMap::from([("parent_font".to_string(), Value::Bool(true))]);
assert_eq!(effective_face(&props, Some(&font)), Face::Bold);
assert_eq!(effective_face(&props, None), Face::Regular);
```
