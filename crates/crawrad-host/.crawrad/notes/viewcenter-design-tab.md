---
id: viewcenter-design-tab
kind: doc
target_file: src/lib.rs
line_hint: 1
author: 
created: 
title: "ViewCenter::design_tab"
tags: []
signature: "pub fn design_tab(self , flow_only : bool) -> Self"
---

Where the Design tab leads; a flow with no form stays the flow.

# Examples

```rust
use crawrad_host::ViewCenter;

assert_eq!(ViewCenter::Code.design_tab(true), ViewCenter::Flow);
assert_eq!(ViewCenter::Code.design_tab(false), ViewCenter::Design);
assert_eq!(ViewCenter::FormSource.design_tab(true), ViewCenter::FormSource);
```
