---
id: tab-order-active-control
kind: doc
target_file: src/tab_order.rs
line_hint: 100
author: 
created: 
title: "active_control"
tags: []
signature: "pub fn active_control (cx : & mut Cx , stops : & [TabStop] , names : & [& str] , seen : & mut Option < String > , active : & mut Option < String > ,) -> bool"
---

Keeps a form's `active_control` and the keyboard saying the same thing.

The generated `handle_event` calls this after the widgets have had the event,
with the stops the Tab call uses and the name of each. `active` is the
property of the form and `seen` is what it was after the last call: when the
two differ the form's code wrote it, and the keyboard follows. Otherwise the
property is told who has the keyboard now.

- A name moves the keyboard to that control. One not drawn yet, as in
  `OnCreate`, gets it once it is on the screen.
- `None` leaves the keyboard with nobody. That is when it answers `true`, and
  the generated form tells its `FocusRouter`, so that the control gets `OnExit`.
- The name of a control that is hidden, disabled or unknown changes nothing,
  and the property goes back to what it was.

# Examples

```rust,no_run
// Makepad Cx requires the Makepad application runtime.
use makepad_widgets::Cx;
use crawrad_runtime_makepad::tab_order::active_control;

fn after_the_widgets(cx: &mut Cx, seen: &mut Option<String>, active: &mut Option<String>) {
    active_control(cx, &[], &[], seen, active);
}
```
