---
id: targets-makepad-drawing-input-bg-color
kind: doc
target_file: src/targets/makepad/drawing.rs
line_hint: 16
author: 
created: 
title: "INPUT_BG_COLOR"
tags: []
signature: "pub const INPUT_BG_COLOR : & str = \"(CRAWRAD_COLOR_INPUT_BG)\""
---

Input and list background color.

# Examples

```rust
use crawrad_codegen::targets::makepad::drawing::INPUT_BG_COLOR;

assert!(INPUT_BG_COLOR.starts_with("(CRAWRAD_COLOR_"));
```
