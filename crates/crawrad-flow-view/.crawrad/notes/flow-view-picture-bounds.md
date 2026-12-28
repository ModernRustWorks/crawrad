---
id: flow-view-picture-bounds
kind: doc
target_file: src/lib.rs
line_hint: 1
author: 
created: 
title: "FlowPicture::bounds"
tags: []
signature: "pub fn bounds(&self) -> Option<(f64, f64, f64, f64)>"
---

What the nodes, lines and labels take: left, top, right and bottom.

# Examples

```rust
use crawrad_flow_view::FlowPicture;

assert_eq!(FlowPicture::default().bounds(), None);
```
