---
id: flow-view-picture-arrow-at
kind: doc
target_file: src/lib.rs
line_hint: 145
author: 
created: 
title: "FlowPicture::arrow_at"
tags: []
signature: "pub fn arrow_at(& self , x : f64 , y : f64) -> Option < usize >"
---

The arrow whose label pill or line is hit at `(x, y)`, topmost first.

# Examples

```rust
use crawrad_flow_view::{FlowArrow, FlowPicture};

let pic = FlowPicture {
    arrows: vec![FlowArrow { points: vec![(0.0, 0.0), (100.0, 0.0)], ..Default::default() }],
    ..Default::default()
};
assert_eq!(pic.arrow_at(50.0, 2.0), Some(0));
```
