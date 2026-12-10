---
id: viewcenter-to-center-view
kind: doc
target_file: src/lib.rs
line_hint: 83
author: 
created: 
title: "to_center_view"
tags: []
signature: "pub fn to_center_view (self) -> crawrad_project :: source :: CenterView"
---

Gives which of the two text views shows this centre.

# Examples

```rust
use crawrad_host::ViewCenter;
use crawrad_project::source::CenterView;

assert_eq!(ViewCenter::Code.to_center_view(), CenterView::Code);
assert_eq!(ViewCenter::Design.to_center_view(), CenterView::FormSource);
```
