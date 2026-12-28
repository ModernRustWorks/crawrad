---
id: flow-piece-said
kind: doc
target_file: src/flow_piece.rs
line_hint: 99
author: 
created: 
title: "said"
tags: []
signature: "pub fn said(mut piece: Entity, what: &str, to: &str) -> Result<Entity, String>"
---

`piece` with one thing written in the Inspector: `what` is its name in a tool.

# Errors
Returns an error if a number is not one, or the piece has no such thing.

# Examples

```rust
use crawrad_host::flow_piece::{of_kind, said};

let piece = said(of_kind("box").unwrap(), "x", "40").unwrap();
assert_eq!(piece.rect.x, 40.0);
assert!(said(piece, "x", "left").is_err());
```
