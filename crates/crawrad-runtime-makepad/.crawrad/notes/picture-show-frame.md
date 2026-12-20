---
id: picture-show-frame
kind: doc
target_file: src/picture.rs
line_hint: 74
author: 
created: 
title: "show_frame"
tags: []
signature: "pub fn show_frame (cx : & mut Cx , ui : & WidgetRef , path : & [LiveId] , frame : Option < (u32 , u32 , u64 , & [u32]) > , shown : & mut FrameShown , bytes_shown : & mut Shown)"
---

Uploads and displays a live BGRA pixel frame at `path`, reusing the texture.

Skips work when the frame `version` matches `shown`. When `frame` returns to
`None`, clears the texture and resets `bytes_shown` so any static picture
re-uploads on the next sync.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use makepad_widgets::{live_id, Cx, LiveId, WidgetRef};
use crawrad_runtime_makepad::picture::{show_frame, FrameShown, Shown};

fn update_frame(cx: &mut Cx, ui: &WidgetRef, shown: &mut FrameShown, bytes_shown: &mut Shown) {
    show_frame(cx, ui, &[live_id!(img_logo)], None, shown, bytes_shown);
}
```
