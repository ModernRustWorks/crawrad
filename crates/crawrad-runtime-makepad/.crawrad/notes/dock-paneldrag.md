---
id: dock-paneldrag
kind: doc
target_file: src/dock.rs
line_hint: 266
author: 
created: 
title: "PanelDrag"
tags: []
signature: "pub struct PanelDrag"
---

A panel pulled by its header to another place of the dock.

For a dock with no bar of tabs, which is where Makepad starts a drag.

# Examples

```rust
use crawrad_runtime_makepad::dock::PanelDrag;

let drag = PanelDrag::default();
assert!(format!("{drag:?}").contains("None"));
```
