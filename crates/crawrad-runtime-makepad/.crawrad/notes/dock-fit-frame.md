---
id: dock-fit-frame
kind: doc
target_file: src/dock.rs
line_hint: 179
author: 
created: 
title: "fit_frame"
tags: []
signature: "pub fn fit_frame(cx: &mut Cx, panel: &ViewRef, joined: bool, gap: f64)"
---

The frame of a side panel, for where it is docked.

It is open to what is on its left when `joined`, and a whole card `gap` away
from it when not.

The frame's shader reads `instance joined`. Written only when it changes, so
it may be called with every picture.

# Examples

```rust,no_run
use crawrad_runtime_makepad::dock::fit_frame;
use makepad_widgets::*;

fn beside_the_editor(cx: &mut Cx, inspector: &ViewRef) {
    fit_frame(cx, inspector, false, 3.0);
}
```
