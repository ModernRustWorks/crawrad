---
id: caption-make-room
kind: doc
target_file: src/caption.rs
line_hint: 32
author: 
created: 
title: "make_room"
tags: []
signature: "pub fn make_room (cx : & mut Cx , ui : & WidgetRef , form : DVec2)"
---

Opens the window with the whole form visible under its title bar.

On Windows Makepad draws the title bar inside the window, so a window as tall
as the form showed 27 px less of it, with a scroll bar (#420). The generated app
calls this at `Event::Startup`, which comes before the window is created. Where
the system draws the bar, the size is the form's own.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{Cx, WidgetRef, dvec2};
use crawrad_runtime_makepad::caption::make_room;

fn on_startup(cx: &mut Cx, ui: &WidgetRef) {
    make_room(cx, ui, dvec2(640.0, 420.0));
}
```
