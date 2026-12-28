---
id: caption-show-maximized
kind: doc
target_file: src/caption.rs
line_hint: 80
author: 
created: 
title: "show_maximized"
tags: []
signature: "pub fn show_maximized (cx : & mut Cx , ui : & WidgetRef , maximized : bool)"
---

Shows the restore glyph on the maximize button while the window is maximized.

The generated window's maximize button (`CrawradCaptionMax`) draws a single
square, or the two-square restore glyph while the window is maximized (#404).
Makepad reports a maximized window as `is_fullscreen` in its geometry on
Windows, so the generated app calls this on every `WindowGeomChange`.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{Cx, WidgetRef};
use crawrad_runtime_makepad::caption::show_maximized;

fn on_geometry(cx: &mut Cx, ui: &WidgetRef, maximized: bool) {
    show_maximized(cx, ui, maximized);
}
```
