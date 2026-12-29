---
id: remember-reachable
kind: doc
target_file: src/remember.rs
line_hint: 95
author: 
created: 
title: "reachable"
tags: []
signature: "pub fn reachable(window: ScreenRect, work: ScreenRect) -> ScreenRect"
---

Where a window kept as `window` opens on a monitor whose work area is `work`.

The same place while its title bar can be reached; otherwise inside the
monitor, and no bigger than it.

# Examples

```rust
use crawrad_os::ScreenRect;
use crawrad_runtime_makepad::remember::reachable;

let work = ScreenRect { x: 0.0, y: 0.0, width: 1920.0, height: 1040.0 };
let gone = ScreenRect { x: 2500.0, y: 100.0, width: 800.0, height: 600.0 };
assert_eq!(reachable(gone, work).x, 1120.0);
```
