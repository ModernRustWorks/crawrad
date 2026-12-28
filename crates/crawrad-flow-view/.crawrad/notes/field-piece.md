---
id: field-piece
kind: doc
target_file: src/field.rs
line_hint: 25
author: 
created: 
title: "FieldPiece"
tags: []
signature: "pub struct FieldPiece"
---

One piece of the scene, in the pixels of the field.

# Examples

```rust
use crawrad_flow_view::{FieldPiece, FlowRect, PieceLook};

let piece = FieldPiece {
    name: "ball".into(),
    rect: FlowRect { x: 0.0, y: 0.0, w: 20.0, h: 20.0 },
    look: PieceLook::Box { color: "#ffffff".into() },
    collides: true,
};
assert_eq!(piece.name, "ball");
```
