---
id: remember-windowmemory-follow
kind: doc
target_file: src/remember.rs
line_hint: 125
author: 
created: 
title: "WindowMemory::follow"
tags: []
signature: "pub fn follow(&mut self, cx: &mut Cx, event: &Event, app: &str) -> bool"
---

Follows one event of the program named `app`; called with every one.

The first news of the window puts it back as it was left, and only then
the answer is `true`: what the form asks for its first opening
(`WindowState`, `Position`) is not to be done.

# Examples

```rust,no_run
use crawrad_runtime_makepad::remember::WindowMemory;
use makepad_widgets::*;

fn handle(memory: &mut WindowMemory, cx: &mut Cx, event: &Event) {
    if !memory.follow(cx, event, "my_app") {
        // the first opening: as the form was designed
    }
}
```
