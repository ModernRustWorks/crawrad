---
id: components-drawing-componentdrawing-carries-floating-label
kind: doc
target_file: src/components/drawing.rs
line_hint: 186
author: 
created: 
title: "carries_floating_label"
tags: []
signature: "fn carries_floating_label (& self) -> bool"
---

Whether this class carries the floating label of #33.

The switch lives on the class, not in a list of names somewhere, because it
has to say the same thing the GENERATOR says. A class that paints a label the
application will never show makes the canvas lie, which is the one thing #582
forbids.

That is why the `DateTimePicker` answers `false` today: it draws through
[`crate::components::edit::draw_text_box`] and would get the label for free,
but it has an `emit_dsl` of its own with no label in it. The owner saw the
consequence of the free ride on 06/12/2026 — a label on the canvas, nothing in
the running application. The two sides are turned on together, in #184, or
not at all.

# Examples

```ignore
impl ComponentDrawing for Drawing {
    fn carries_floating_label(&self) -> bool {
        true
    }
}
```
