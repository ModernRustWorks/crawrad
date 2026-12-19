---
id: flow-view-picture-events
kind: doc
target_file: src/lib.rs
line_hint: 1
author: 
created: 
title: "FlowPicture::events"
tags: []
signature: "pub fn events(& self) -> & [FlowEventRow]"
---

The selected scene's events, or none.

# Examples

```rust
use crawrad_flow_view::{FlowEventRow, FlowNode, FlowPicture};

let mut pic = FlowPicture {
    nodes: vec![FlowNode { title: "Title".into(), ..Default::default() }],
    scene_events: vec![vec![FlowEventRow { label: "OnEnter".into(), handler: None }]],
    ..Default::default()
};
assert!(pic.events().is_empty());
pic.select(0);
assert_eq!(pic.events()[0].label, "OnEnter");
```
