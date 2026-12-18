---
id: game-view-ref-frame
kind: doc
target_file: src/game.rs
line_hint: 386
author: 
created: 
title: "GameViewRef::frame"
tags: []
signature: "pub fn frame(&self, cx: &mut Cx, event: &Event) -> Option<Ctx>"
---

Advances input state and returns `Some(Ctx)` on `NextFrame`.

# Examples

```rust,no_run
use crawrad_runtime_makepad::game::GameViewRef;
use makepad_widgets::{Cx, Event};

fn tick(view: &GameViewRef, cx: &mut Cx, event: &Event) {
    let _ = view.frame(cx, event);
}
```
