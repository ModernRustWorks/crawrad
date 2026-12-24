---
id: faces-apply
kind: doc
target_file: src/faces.rs
line_hint: 1
author: 
created: 
title: "apply"
tags: []
signature: "pub fn apply (cx : & mut Cx , widget : & WidgetRef , face : Face)"
---

Writes the text of `widget` in `face`.

The face is written every time, and none is remembered: a widget has no name
that outlives it, and one of a new form can take the place in memory of one
that is gone. A title, bold in the theme, asks for `Face::heading`.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::faces::{Face, apply};
use makepad_widgets::{Cx, WidgetRef};

fn make_bold(cx: &mut Cx, title: &WidgetRef) {
    apply(cx, title, Face::Bold);
}
```
