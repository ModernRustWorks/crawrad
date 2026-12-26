---
id: anchors-glyph-origin
kind: doc
target_file: src/anchors.rs
line_hint: 101
author: 
created: 
title: "glyph_origin"
tags: []
signature: "pub fn glyph_origin (button : (f64 , f64 , f64 , f64) , caption : f64) -> (f64 , f64)"
---

Computes the origin of a 16 px glyph centred with its caption on a button.

# Examples

```rust
use crawrad_runtime_makepad::anchors::glyph_origin;
assert_eq!(glyph_origin((100.0, 50.0, 90.0, 32.0), 30.0), (120.0, 58.0));
assert_eq!(glyph_origin((100.0, 50.0, 32.0, 32.0), 0.0), (108.0, 58.0));
```
