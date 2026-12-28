---
id: components-drawing-measure-of
kind: doc
target_file: src/components/drawing.rs
line_hint: 1
author: 
created: 
title: "measure_of"
tags: []
signature: "pub fn measure_of (c : & MakepadCtl , key : & str , default : i64) -> f32"
---

A whole number property that is a measure: never below zero.

# Examples

```rust
use crawrad_runtime_makepad::MakepadCtl;
use crawrad_runtime_makepad::components::measure_of;

fn read(c: &MakepadCtl) -> f32 {
    measure_of(c, "border_width", 1)
}
```
