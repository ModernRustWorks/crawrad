---
id: anchors-glyph-origin
kind: doc
target_file: src/anchors.rs
line_hint: 101
author: 
created: 
title: "glyph_origin"
tags: []
signature: "pub fn glyph_origin (button : (f64 , f64 , f64 , f64) , centred : bool) -> (f64 , f64)"
---

Computes the 16 px glyph origin on a button rect: 5 px in, centred vertically.

# Examples

```rust
use crawrad_runtime_makepad::anchors::glyph_origin;
assert_eq!(glyph_origin((100.0, 50.0, 32.0, 32.0), false), (105.0, 58.0));
assert_eq!(glyph_origin((100.0, 50.0, 32.0, 32.0), true), (108.0, 58.0));
```
