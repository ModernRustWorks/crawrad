---
id: canvas-brush-brush-font-points
kind: doc
target_file: src/canvas/brush.rs
line_hint: 658
author: 
created: 
title: "Brush::font_points"
tags: []
signature: "pub fn font_points (& self) -> f32"
---

The font size in POINTS the brush is painting text with.

The component's own when it has one, else `PROBE_FONT_POINTS` — the same 10 pt
baseline the Makepad emitter assumes for a control with no font of its own. A
drawing that needs the size to compute a layout (the floating label of #33)
reads it here instead of keeping a second default.

# Examples

```ignore
let points = p.font_points();
```
