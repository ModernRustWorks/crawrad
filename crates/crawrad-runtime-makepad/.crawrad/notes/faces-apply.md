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

Writes the text of `widget` in `face`, when it is not already.

A widget that never left the regular face is not touched: the theme may give
it another one, as it does to the title of a `Card`.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::faces::{Face, apply};
use makepad_widgets::{Cx, WidgetRef};

fn make_bold(cx: &mut Cx, title: &WidgetRef) {
    apply(cx, title, Face::Bold);
}
```
