---
id: canvas-brush-brush-outlined-box
kind: doc
target_file: src/canvas/brush.rs
line_hint: 1
author: 
created: 
title: "Brush::outlined_box"
tags: []
signature: "pub fn outlined_box (& mut self , r : Rect , fill : [f32 ; 4] , border : [f32 ; 4] , radius : f64 , width : f64)"
---

A box with an outline of any width, drawn inside its rectangle.

# Examples

```rust
use crawrad_runtime_makepad::Transformacao;
use crawrad_runtime_makepad::canvas::{Brush, Probe};
use makepad_widgets::{Rect, dvec2};

let mut probe = Probe::default();
let mut brush = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
let area = Rect { pos: dvec2(0.0, 0.0), size: dvec2(100.0, 20.0) };
brush.outlined_box(area, [0.0; 4], [1.0; 4], 0.0, 2.0);
assert_eq!(probe.marks()[1].rect.size.x, 96.0);
```
