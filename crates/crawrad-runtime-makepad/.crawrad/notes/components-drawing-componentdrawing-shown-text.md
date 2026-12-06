---
id: components-drawing-componentdrawing-shown-text
kind: doc
target_file: src/components/drawing.rs
line_hint: 196
author: 
created: 
title: "shown_text"
tags: []
signature: "fn shown_text (& self , c : & MakepadCtl) -> String"
---

The text this class SHOWS, which is not always `c.text`.

A `MaskEdit` shows its mask's placeholders over an empty value; a
`DateTimePicker` shows a formatted date and keeps nothing in `text` at all.

Whether the label floats, and how much room
[`ComponentDrawing::overhang_top`] asks the clip for, are both decided from
this one answer. Computing it twice is exactly how the label came to be cut
in half: `draw` handed the shown text over and floated the label, while the
overhang asked `c.text`, found it empty, and gave no room at all.

# Examples

```ignore
fn shown_text(&self, c: &MakepadCtl) -> String {
    iso_to_shown(kind_of(c), value_of(c))
}
```
