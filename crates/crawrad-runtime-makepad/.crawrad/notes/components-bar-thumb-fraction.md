---
id: components-bar-thumb-fraction
kind: doc
target_file: src/components/bar.rs
line_hint: 40
author: 
created: 
title: "THUMB_FRACTION"
tags: []
signature: "pub const THUMB_FRACTION : f64 = crate :: shared_geometry :: BAR_THUMB . 0 as f64"
---

How much of the track the thumb takes up when it fits.

# Examples

```rust
use crawrad_runtime_makepad::components::bar::THUMB_FRACTION;

assert!((THUMB_FRACTION - 0.3).abs() < 1e-6);
```
