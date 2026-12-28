---
id: flow-piece-with
kind: doc
target_file: src/flow_piece.rs
line_hint: 1
author: 
created: 
title: "with"
tags: []
signature: "pub fn with(mut piece : Entity , args : & Value) -> Result < Entity , String >"
---

`piece` with what `args` says of its place, its look and `collides`.

It takes `x`, `y`, `w`, `h`, `color`, `text`, `size` and `collides`. What is not there, or is null, stays as it is.

# Errors

Returns an error if a value is of another type, or a box is given `text` or `size`.

# Examples

```rust
use crawrad_host::flow_piece::{of_kind, with};
use serde_json::json;

let piece = with(of_kind("box").unwrap(), &json!({ "x": 10, "collides": true })).unwrap();
assert_eq!((piece.rect.x, piece.rect.y), (10.0, 260.0));
assert!(piece.collides);
```
