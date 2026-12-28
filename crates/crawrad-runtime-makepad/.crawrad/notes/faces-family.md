---
id: faces-family
kind: doc
target_file: src/faces.rs
line_hint: 1
author: 
created: 
title: "family"
tags: []
signature: "pub fn family (cx : & mut Cx , face : Face) -> Option < FontFamily >"
---

The font family of `face`, for a `DrawText` the caller owns.

`None` when the application's main document does not name `<CrawradFaces> {}`.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::faces::{Face, family};
use makepad_widgets::{Cx, DrawText};

fn write_bold(cx: &mut Cx, text: &mut DrawText) {
    if let Some(bold) = family(cx, Face::Bold) {
        text.text_style.font_family = bold;
    }
}
```
