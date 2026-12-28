---
id: flow-piece-of-kind
kind: doc
target_file: src/flow_piece.rs
line_hint: 1
author: 
created: 
title: "of_kind"
tags: []
signature: "pub fn of_kind(kind : & str) -> Result < Entity , String >"
---

A new piece of `kind`, in the middle of the field.

# Errors

Returns an error if `kind` is not `box` or `text`.

# Examples

```rust
use crawrad_host::flow_piece::of_kind;

let piece = of_kind("box").unwrap();
assert_eq!((piece.rect.x, piece.rect.y), (360.0, 260.0));
assert!(of_kind("button").is_err());
```
