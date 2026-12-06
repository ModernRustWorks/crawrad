---
id: components-drawing-componentdrawing-overhang-top
kind: doc
target_file: src/components/drawing.rs
line_hint: 152
author: 
created: 
title: "ComponentDrawing::overhang_top"
tags: []
signature: "fn overhang_top (& self , _c : & MakepadCtl , _points : f32) -> f32"
---

How far above its own box this class draws, in px (#33).

Zero for everything but the three text fields, whose floating label sits ON the
top border and so half outside the rectangle. The clip of the box's own content
grows by this much, and only upward.

# Examples

```ignore
fn overhang_top(&self, c: &MakepadCtl, points: f32) -> f32 {
    label_overhang(c, points, &c.text)
}
```
