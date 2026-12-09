---
id: icon-cell
kind: doc
target_file: src/icon.rs
line_hint: 1
author: 
created: 
title: "CELL"
tags: []
signature: "pub const CELL : f32 = 32.0"
---

How many pixels a cell of the icon strip is rasterised at.

Apart from `GRID`, which is the space the drawings are authored in. The two
were one number, and that tied the size an icon is DRAWN at to the space its
coordinates live in: growing the icon meant rescaling every drawing.

Bigger than the largest drawn size, never smaller: a cell asked to stretch
is a blurred icon.

# Examples

```rust
assert!(crawrad_ir::icon::CELL >= crawrad_ir::icon::GRID);
```
