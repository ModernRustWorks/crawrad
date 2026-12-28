---
id: faces-over
kind: doc
target_file: src/faces.rs
line_hint: 1
author: 
created: 
title: "over"
tags: []
signature: "pub fn over (cx : & mut Cx , face : Face) -> Vec < LiveNode >"
---

The nodes that put `face` on any widget with a `draw_text`.

Empty when the application's main document does not name `<CrawradFaces> {}`:
the widget then keeps the face it has.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::faces::{Face, over};
use makepad_widgets::{Cx, WidgetRef};

fn make_italic(cx: &mut Cx, field: &WidgetRef) {
    let nodes = over(cx, Face::Italic);
    if !nodes.is_empty() {
        field.apply_over(cx, &nodes);
    }
}
```
