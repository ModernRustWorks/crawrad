---
id: props-props-remember-window
kind: doc
target_file: src/props.rs
line_hint: 1286
author: 
created: 
title: "remember_window"
tags: []
signature: "pub fn remember_window(default: bool) -> PropDesc"
---

The program opens as its window was left (`RememberWindow`).

The main form's: where the window was, how big, and whether it was
maximized. From the second time on it wins over `Position` and `WindowState`.

# Examples

```rust
use crawrad_registry::Props;

let p = Props::remember_window(true);
assert_eq!(p.display, "RememberWindow");
```
