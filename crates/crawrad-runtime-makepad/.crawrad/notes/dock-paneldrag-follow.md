---
id: dock-paneldrag-follow
kind: doc
target_file: src/dock.rs
line_hint: 324
author: 
created: 
title: "PanelDrag::follow"
tags: []
signature: "pub fn follow(&mut self, cx: &mut Cx, event: &Event, dock: &DockRef, panels: &[LiveId]) -> (bool, Option<(LiveId, DVec2)>)"
---

Shows where the panel would go, and answers where it was dropped.

The first answer is `true` when the event was of a panel being dragged;
the second is its tab and the point.

Called before the widgets see the event, or the one under the mouse
would take the panel for something of its own.

# Examples

```rust,no_run
use crawrad_runtime_makepad::dock::PanelDrag;
use makepad_widgets::*;

fn before_the_widgets(
    drag: &mut PanelDrag,
    cx: &mut Cx,
    event: &Event,
    dock: &DockRef,
    tools: LiveId,
) -> bool {
    let (ours, dropped) = drag.follow(cx, event, dock, &[tools]);
    if let Some((tab, at)) = dropped {
        dock.drop_move(cx, at, tab);
    }
    ours
}
```
