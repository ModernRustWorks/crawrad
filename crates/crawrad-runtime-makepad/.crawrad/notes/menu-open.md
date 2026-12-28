---
id: menu-open
kind: doc
target_file: src/menu.rs
line_hint: 55
author: 
created: 
title: "open"
tags: []
signature: "pub fn open (cx : & mut Cx , list : & WidgetRef , body : & WidgetRef , at : DVec2 , size : (f64 , f64))"
---

Shows and positions a popup menu view at `at` inside `body`.

Shows the `list` with its top-left corner at `at` (window coordinates),
placed in the `body` that holds it. A list of `size` that would pass an edge of the
form opens as far back as it takes to be seen whole.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{dvec2, Cx, WidgetRef};
use crawrad_runtime_makepad::menu::open;

fn show_menu(cx: &mut Cx, list: &WidgetRef, body: &WidgetRef) {
    open(cx, list, body, dvec2(100.0, 50.0), (140.0, 78.0));
}
```
