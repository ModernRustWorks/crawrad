---
id: flow-view-picture-extent
kind: doc
target_file: src/lib.rs
line_hint: 67
author: 
created: 
title: "FlowPicture::extent"
tags: []
signature: "pub fn extent(& self) -> (f64 , f64)"
---

Returns the canvas size needed to show every node and arrow plus a 60 px margin.

# Examples

```rust
use crawrad_flow_view::FlowPicture;

let pic = FlowPicture::default();
assert_eq!(pic.extent(), (60.0, 60.0));
```
