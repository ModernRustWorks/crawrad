---
id: tab-order-release-disabled
kind: doc
target_file: src/tab_order.rs
line_hint: 38
author: 
created: 
title: "release_disabled"
tags: []
signature: "pub fn release_disabled (cx : & mut Cx , stops : & [TabStop]) -> bool"
---

Takes the keyboard back off any stop that is disabled, and says so.

Tab already skips it -- `tab_key` walks only the stops that are on -- but a
click is a different door. Makepad's `TextInput` takes the key focus on
`FingerDown` without ever consulting `disabled`, because its `set_disabled`
does nothing but toggle the animator, so a disabled edit still answered a
click with a blinking caret and looked exactly like a read-only one.

The generated `handle_event` calls this after the widgets have had the event,
with the same stops the Tab call uses, and the focus goes back to nothing.

# Examples

```rust,no_run
// Makepad Cx requires the Makepad application runtime.
use makepad_widgets::Cx;
use crawrad_runtime_makepad::tab_order::release_disabled;

fn after_the_widgets(cx: &mut Cx) {
    let _released = release_disabled(cx, &[]);
}
```
