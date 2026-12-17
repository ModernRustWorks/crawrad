---
id: targets-makepad-drawing-border-color
kind: doc
target_file: src/targets/makepad/drawing.rs
line_hint: 13
author: 
created: 
title: "BORDER_COLOR"
tags: []
signature: "pub const BORDER_COLOR : & str = \"(CRAWRAD_COLOR_BORDER)\""
---

Border and outline color for controls.

# Examples

```rust
use crawrad_codegen::targets::makepad::drawing::BORDER_COLOR;

assert!(BORDER_COLOR.starts_with("(CRAWRAD_COLOR_"));
```
