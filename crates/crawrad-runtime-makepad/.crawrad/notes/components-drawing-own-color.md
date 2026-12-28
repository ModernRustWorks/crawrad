---
id: components-drawing-own-color
kind: doc
target_file: src/components/drawing.rs
line_hint: 1
author: 
created: 
title: "own_color"
tags: []
signature: "pub fn own_color (c : & MakepadCtl) -> Option < [f32 ; 4] >"
---

The control's `Color`, when it does not take the form's.

# Examples

```rust
use crawrad_runtime_makepad::MakepadCtl;
use crawrad_runtime_makepad::components::own_color;

fn read(c: &MakepadCtl) -> Option<[f32; 4]> {
    own_color(c)
}
```
