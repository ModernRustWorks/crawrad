---
id: flow-piece-describe
kind: doc
target_file: src/flow_piece.rs
line_hint: 1
author: 
created: 
title: "describe"
tags: []
signature: "pub fn describe(piece : & Entity) -> Value"
---

A piece as `view.get_flow` shows it, with the same names its tools take.

# Examples

```rust
use crawrad_host::flow_piece::{describe, of_kind};

assert_eq!(describe(&of_kind("text").unwrap())["kind"], "text");
```
