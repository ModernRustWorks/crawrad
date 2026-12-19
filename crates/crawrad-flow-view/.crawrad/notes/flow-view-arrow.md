---
id: flow-view-arrow
kind: doc
target_file: src/lib.rs
line_hint: 30
author: 
created: 
title: "FlowArrow"
tags: []
signature: "pub struct FlowArrow"
---

Transition polyline and label on the flow canvas.

# Examples

```rust
use crawrad_flow_view::FlowArrow;

let arrow = FlowArrow { label: "Key Space".to_string(), ..Default::default() };
assert_eq!(arrow.label, "Key Space");
```
