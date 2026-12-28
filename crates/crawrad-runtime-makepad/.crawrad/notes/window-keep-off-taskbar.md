---
id: window-keep-off-taskbar
kind: doc
target_file: src/window.rs
line_hint: 85
author: 
created: 
title: "keep_off_taskbar"
tags: []
signature: "pub fn keep_off_taskbar () -> bool"
---

Keeps a maximized window inside the monitor's work area.

Maximized, a borderless Makepad window would cover the taskbar and spill
past the screen edge, cutting the caption's Close button (#405). This
installs, once, the handling the IDE's own window has
(`crawrad_os::prepare_main_window`), so the system's maximize — the caption
button, a double-click, Win+Up — lands in the work area. It answers `false`
until the window exists; the generated app calls it on every
`WindowGeomChange`, and after the first success it does nothing.

# Examples

```rust,no_run
use crawrad_runtime_makepad::window::keep_off_taskbar;

// In a generated app, on a window geometry change:
let _ready = keep_off_taskbar();
```
