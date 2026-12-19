---
id: flow-view-picture-select
kind: doc
target_file: src/lib.rs
line_hint: 1
author: 
created: 
title: "FlowPicture::select"
tags: []
signature: "pub fn select(& mut self , i : usize)"
---

Selects node `i`; an index out of range is ignored.

# Examples

```rust
use crawrad_flow_view::{FlowEventRow, FlowNode, FlowPicture};

let mut pic = FlowPicture {
    nodes: vec![FlowNode { title: "Title".into(), ..Default::default() }],
    scene_events: vec![vec![FlowEventRow { label: "OnEnter".into(), handler: None }]],
    ..Default::default()
};
pic.select(9);
assert_eq!(pic.selected, None);
pic.select(0);
assert_eq!(pic.selected, Some(0));
```
