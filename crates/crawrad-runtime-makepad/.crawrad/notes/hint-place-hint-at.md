---
id: hint-place-hint-at
kind: doc
target_file: src/hint_place.rs
line_hint: 1
author: 
created: 
title: "hint_at"
tags: []
signature: "pub fn hint_at(mouse: DVec2, window: DVec2, text: &str) -> DVec2"
---

Where a hint starts so that it stays inside the window.

# Examples

```rust
use crawrad_runtime_makepad::hint_place::hint_at;
use makepad_widgets::dvec2;

let at = hint_at(dvec2(20.0, 60.0), dvec2(800.0, 600.0), "Explorer");
assert_eq!(at, dvec2(32.0, 80.0));
```
