---
id: dock-paneldrag-pull
kind: doc
target_file: src/dock.rs
line_hint: 285
author: 
created: 
title: "PanelDrag::pull"
tags: []
signature: "pub fn pull(&mut self, cx: &mut Cx, event: &Event, dock: &DockRef, shown: &[LiveId])"
---

Starts the drag when one of `panels` is pulled by its header.

Called after the widgets saw the event: a press that a button of the
header took pulls nothing. The body of the window, behind every panel,
takes what nothing else did, and that one still pulls.

# Examples

```rust,no_run
use crawrad_runtime_makepad::dock::PanelDrag;
use makepad_widgets::*;

fn after_the_widgets(drag: &mut PanelDrag, cx: &mut Cx, event: &Event, dock: &DockRef) {
    drag.pull(cx, event, dock, &[live_id!(tools)]);
}
```
