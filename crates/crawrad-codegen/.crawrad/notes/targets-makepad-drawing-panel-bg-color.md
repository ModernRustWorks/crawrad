---
id: targets-makepad-drawing-panel-bg-color
kind: doc
target_file: src/targets/makepad/drawing.rs
line_hint: 10
author: 
created: 
title: "PANEL_BG_COLOR"
tags: []
signature: "pub const PANEL_BG_COLOR : & str = \"(CRAWRAD_COLOR_PANEL_BG)\""
---

Default background color for panels and groupings.

# Examples

```rust
use crawrad_codegen::targets::makepad::drawing::PANEL_BG_COLOR;

assert!(PANEL_BG_COLOR.starts_with("(CRAWRAD_COLOR_"));
```
