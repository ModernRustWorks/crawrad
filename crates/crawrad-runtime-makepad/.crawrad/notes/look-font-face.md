---
id: look-font-face
kind: doc
target_file: src/look.rs
line_hint: 1
author: 
created: 
title: "font_face"
tags: []
signature: "pub fn font_face (cx : & mut Cx , widget : & WidgetRef , bold : bool , italic : bool)"
---

The text of `widget` in bold, in italic, in both or in neither.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::look::font_face;
use makepad_widgets::{Cx, WidgetRef};

fn make_bold(cx: &mut Cx, widget: &WidgetRef) {
    font_face(cx, widget, true, false);
}
```
