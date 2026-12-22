---
id: components-bar-min-thumb
kind: doc
target_file: src/components/bar.rs
line_hint: 43
author: 
created: 
title: "MIN_THUMB"
tags: []
signature: "pub const MIN_THUMB : f32 = crate :: shared_geometry :: BAR_THUMB . 1"
---

The smallest thumb one can still grab — **when the track allows it**.

# Examples

```rust
use crawrad_runtime_makepad::components::bar::MIN_THUMB;

assert_eq!(MIN_THUMB, 8.0);
```
