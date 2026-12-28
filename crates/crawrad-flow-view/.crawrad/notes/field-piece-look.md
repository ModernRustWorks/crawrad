---
id: field-piece-look
kind: doc
target_file: src/field.rs
line_hint: 11
author: 
created: 
title: "PieceLook"
tags: []
signature: "pub enum PieceLook"
---

How a piece of a scene looks.

# Examples

```rust
use crawrad_flow_view::PieceLook;

let look = PieceLook::Box { color: "#ff8a3d".into() };
assert!(matches!(look, PieceLook::Box { .. }));
```
