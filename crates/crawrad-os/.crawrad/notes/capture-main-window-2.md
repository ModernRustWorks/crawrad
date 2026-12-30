---
id: capture-main-window-2
kind: doc
target_file: src/lib.rs
line_hint: 511
author: 
created: 
title: "capture_main_window"
tags: []
signature: "pub fn capture_main_window (region : Option < [i32 ; 4] >) -> Option < Capture >"
---

Captures the program's largest window on Linux and macOS, or a part of it.

`region` is in pixels from the window's top-left corner, and clamped to it.
`None` when there is no desktop or no visible window, and
on macOS outside the main thread.

# Examples

```
assert!(crawrad_os::capture_main_window(None).is_none());
```
