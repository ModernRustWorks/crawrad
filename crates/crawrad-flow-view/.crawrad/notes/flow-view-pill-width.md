---
id: flow-view-pill-width
kind: doc
target_file: src/lib.rs
line_hint: 19
author: 
created: 
title: "pill_width"
tags: []
signature: "pub fn pill_width(label : & str) -> f64"
---

Width of an arrow's trigger pill in canvas pixels.

# Examples

```rust
use crawrad_flow_view::pill_width;

assert!(pill_width("Key Space") > pill_width(""));
```
