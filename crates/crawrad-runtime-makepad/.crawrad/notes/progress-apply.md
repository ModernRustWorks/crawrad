---
id: progress-apply
kind: doc
target_file: src/progress.rs
line_hint: 20
author: 
created: 
title: "apply"
tags: []
signature: "pub fn apply (cx : & mut Cx , ui : & WidgetRef , path : & [LiveId] , fraction : f64 , vertical : bool ,)"
---

Fills the progress bar up to the current fraction.

Fills the `bar` inside ProgressBar `path` up to `fraction` of the size the control
has on the screen: from the left, or from the bottom when `vertical`.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{live_id, Cx, LiveId, WidgetRef};
use crawrad_runtime_makepad::progress::apply;

fn update_progress(cx: &mut Cx, ui: &WidgetRef) {
    apply(cx, ui, &[live_id!(bar1)], 0.5, false);
}
```
