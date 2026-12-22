---
id: components-drawing-color-of
kind: doc
target_file: src/components/drawing.rs
line_hint: 1
author: 
created: 
title: "color_of"
tags: []
signature: "pub fn color_of (c : & MakepadCtl , key : & str) -> Option < [f32 ; 4] >"
---

A colour property that was given a colour; alpha 0 is none.

# Examples

```rust
use crawrad_runtime_makepad::MakepadCtl;
use crawrad_runtime_makepad::components::color_of;

fn read(c: &MakepadCtl) -> Option<[f32; 4]> {
    color_of(c, "border_color")
}
```
