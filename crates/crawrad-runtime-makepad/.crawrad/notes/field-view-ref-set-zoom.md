---
id: field-view-ref-set-zoom
kind: doc
target_file: src/field_view.rs
line_hint: 433
author: 
created: 
title: "CrawradFieldViewRef::set_zoom"
tags: []
signature: "pub fn set_zoom(&self, cx: &mut Cx, scale: Option<f64>)"
---

Draws the field at `scale`, or as large as shows all of it.

# Examples

```rust,no_run
use makepad_widgets::Cx;
use crawrad_runtime_makepad::CrawradFieldViewRef;

fn show_all(view: &CrawradFieldViewRef, cx: &mut Cx) {
    view.set_zoom(cx, None);
}
```
