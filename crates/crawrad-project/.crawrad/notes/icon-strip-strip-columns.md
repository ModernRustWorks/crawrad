---
id: icon-strip-strip-columns
kind: doc
target_file: src/icon_strip.rs
line_hint: 18
author: 
created: 
title: "STRIP_COLUMNS"
tags: []
signature: "pub const STRIP_COLUMNS : usize = 16"
---

Cells per row of the icon texture: a grid, not one long row.

One row of 118 cells was 15,104 px wide at 100%. With the interface at 110% it
passed Direct3D 11's 16,384 px limit, and the IDE stopped while opening.
Sixteen columns stay under that limit up to an interface scale of 8.

# Examples

```rust
use crawrad_project::icon_strip::{OVERSAMPLE, STRIP_COLUMNS, strip_pixels};

let side = 32 * 8;
let (width, height, _) = strip_pixels(side, &[]);
assert_eq!(width, STRIP_COLUMNS * (side * OVERSAMPLE) as usize);
assert!(width <= 16_384 && height <= 16_384);
```
