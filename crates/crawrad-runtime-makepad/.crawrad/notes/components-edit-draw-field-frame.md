---
id: components-edit-draw-field-frame
kind: doc
target_file: src/components/edit.rs
line_hint: 67
author: 
created: 
title: "draw_field_frame"
tags: []
signature: "pub fn draw_field_frame (p : & mut Brush , c : & MakepadCtl , r : Rect , content : & str , scene : & Scene , labelled : bool)"
---

The frame of a boxed field, and the label that hangs on it (#184).

Drawn on the designer canvas.

Every boxed field draws its box through here, so the label of #33 reaches
all of them from one place -- as `InputDecoration` does in Flutter, where
the label belongs to the decoration of the box and not to the editor inside
it. What a class draws INSIDE the frame stays its own.

`content` is what the field is showing: the label floats over content and
sits inside the box while there is none.

# Examples

```rust
// Every boxed field calls it: Edit, MaskEdit, DateTimePicker, SpinEdit and
// ComboBox. What each one draws inside the frame is its own.
```
