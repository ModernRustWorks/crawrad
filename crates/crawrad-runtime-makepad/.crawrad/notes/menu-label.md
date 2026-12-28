---
id: menu-label
kind: doc
target_file: src/menu.rs
line_hint: 25
author: 
created: 
title: "label"
tags: []
signature: "pub fn label (text : & str , checked : bool) -> String"
---

Formats a list item caption with check mark and accelerator strip.

What a list item's button shows: the check mark's room and the caption,
without the shortcut, which has its own column (`{item}_key`). The `&`
of the accelerator is not shown (`&&` is one `&`).

# Examples

```rust
assert_eq!(crawrad_runtime_makepad::menu::label("&Open", false), "    Open");
```
