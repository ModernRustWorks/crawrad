---
id: flow-view-set-zoom
kind: doc
target_file: src/flow_view.rs
line_hint: 1
author: 
created: 
title: "CrawradFlowView::set_zoom"
tags: []
signature: "pub fn set_zoom(&mut self, cx: &mut Cx, scale: f64, at: Option<DVec2>)"
---

Draws the flow at a zoom, keeping the point under the mouse in its place.

# Examples

```rust,no_run
use crawrad_runtime_makepad::CrawradFlowView;

let _name = std::any::type_name::<CrawradFlowView>();
```
