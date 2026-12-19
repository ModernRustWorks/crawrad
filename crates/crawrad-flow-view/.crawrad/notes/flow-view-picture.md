---
id: flow-view-picture
kind: doc
target_file: src/lib.rs
line_hint: 45
author: 
created: 
title: "FlowPicture"
tags: []
signature: "pub struct FlowPicture"
---

Complete layout and inspector state for a `.crawflow` canvas.

# Examples

```rust
use crawrad_flow_view::FlowPicture;

let pic = FlowPicture::default();
assert!(pic.nodes.is_empty());
```
