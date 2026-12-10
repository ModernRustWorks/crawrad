---
id: paint-run
kind: doc
target_file: src/paint.rs
line_hint: 203
author: 
created: 
title: "Run"
tags: []
signature: "pub struct Run"
---

A stretch of text drawn one way.

# Examples

```rust
use crawrad_terminal::paint::{Run, Style};

let run = Run { text: "error".to_string(), style: Style::default() };
assert_eq!(run.text, "error");
```
