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

A class that paints one and answers `false` has it cut in half: the answer is
also what makes room above the box, where the label stands.

# Examples

```ignore
impl ComponentDrawing for Drawing {
    fn carries_floating_label(&self) -> bool {
        true
    }
}
```
