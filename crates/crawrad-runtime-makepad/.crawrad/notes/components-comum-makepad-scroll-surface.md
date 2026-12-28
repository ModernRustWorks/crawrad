---
id: components-comum-makepad-scroll-surface
kind: doc
target_file: src/components/comum.rs
line_hint: 88
author: 
created: 
title: "MAKEPAD_SCROLL_SURFACE"
tags: []
signature: "pub const MAKEPAD_SCROLL_SURFACE : [f32 ; 4] = rgb (0x1F , 0x21 , 0x23)"
---

What a ScrollBox paints behind its children, in the designer and the app.

The app's theme calls it `CRAWRAD_COLOR_SURFACE_ALT`. It sits between the form
and a field, so a field on a ScrollBox still reads as one (#420).

# Examples

```rust
use crawrad_runtime_makepad::components::comum::{MAKEPAD_SCROLL_SURFACE, MAKEPAD_WIDGET_INPUT};

assert_ne!(MAKEPAD_SCROLL_SURFACE, MAKEPAD_WIDGET_INPUT);
```
