---
id: canvas-brush-brush-with-face
kind: doc
target_file: src/canvas/brush.rs
line_hint: 1
author: 
created: 
title: "Brush::with_face"
tags: []
signature: "pub fn with_face (& mut self , face : Face , paint : impl FnOnce (& mut Self))"
---

Writes in `face` for the duration of `paint`.

# Examples

```rust
use crawrad_runtime_makepad::Transformacao;
use crawrad_runtime_makepad::canvas::{Brush, Probe};
use crawrad_runtime_makepad::faces::Face;
use makepad_widgets::{Rect, dvec2};

let mut probe = Probe::default();
let mut brush = Brush::probing(&mut probe, Transformacao::new(0.0, 0.0, 1.0));
let area = Rect { pos: dvec2(0.0, 0.0), size: dvec2(100.0, 20.0) };
brush.with_face(Face::Bold, |p| p.write(area, "Title", [1.0; 4], false));
assert_eq!(probe.marks()[0].face, Face::Bold);
```
