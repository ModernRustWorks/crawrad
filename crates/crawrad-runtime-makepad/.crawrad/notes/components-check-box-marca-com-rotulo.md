---
id: components-check-box-marca-com-rotulo
kind: doc
target_file: src/components/check_box.rs
line_hint: 33
author: 
created: 
title: "marca_com_rotulo"
tags: []
signature: "pub (crate) fn marca_com_rotulo (p : & mut Brush , c : & MakepadCtl , r : Rect , redonda : bool)"
---

The square (or round) mark with the label beside it.

It lives here and `RadioButton` calls it: both are the same figure, and the only
difference is the radius. Composition instead of inheritance — and instead of a `match`
with two identical arms, which is where it started.

# The mark size

The side and the room before the words come from `crawrad_ir::mark_size`, times
the scale, **without clamping by the component height**: the generator emits the
same two numbers, so the words start at the same pixel in both.
