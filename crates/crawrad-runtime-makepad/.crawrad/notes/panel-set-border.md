---
id: panel-set-border
kind: doc
target_file: src/panel.rs
line_hint: 1
author: 
created: 
title: "set_border"
tags: []
signature: "pub fn set_border (cx : & mut Cx , panel : & WidgetRef , width : i64 , radius : i64 , color : [f32 ; 4])"
---

The outline and the corners of a `Panel`; alpha 0 keeps the colour it has.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::panel::set_border;
use makepad_widgets::{Cx, WidgetRef};

fn outline(cx: &mut Cx, panel: &WidgetRef) {
    set_border(cx, panel, 1, 8, [0.2, 0.22, 0.23, 1.0]);
}
```
