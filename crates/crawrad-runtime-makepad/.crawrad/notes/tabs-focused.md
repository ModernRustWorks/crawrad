---
id: tabs-focused
kind: doc
target_file: src/tabs.rs
line_hint: 28
author: 
created: 
title: "focused"
tags: []
signature: "pub fn focused (cx : & Cx , tab : & WidgetRef) -> bool"
---

Whether the widget `tab`, a tab button or any other, has the keyboard.

Who asks `key_focus` of makepad gets a wrong answer before the first draw: the
widget has no area then, and an empty area is also what the keyboard holds when
nobody has it (#139). A control that was off, in a hidden page, passed for who had
the keyboard, and took it from everyone. All of this crate asks here.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{Cx, WidgetRef};
use crawrad_runtime_makepad::tabs::focused;

fn check_focus(cx: &Cx, tab: &WidgetRef) {
    let _f = focused(cx, tab);
}
```
