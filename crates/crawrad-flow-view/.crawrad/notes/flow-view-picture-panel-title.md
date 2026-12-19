---
id: flow-view-picture-panel-title
kind: doc
target_file: src/lib.rs
line_hint: 1
author: 
created: 
title: "FlowPicture::panel_title"
tags: []
signature: "pub fn panel_title(& self) -> String"
---

The events column's title: `"<Scene> Scene"`, or empty with no selection.

# Examples

```rust
use crawrad_flow_view::{FlowEventRow, FlowNode, FlowPicture};

let mut pic = FlowPicture {
    nodes: vec![FlowNode { title: "Title".into(), ..Default::default() }],
    scene_events: vec![vec![FlowEventRow { label: "OnEnter".into(), handler: None }]],
    ..Default::default()
};
assert_eq!(pic.panel_title(), "");
pic.select(0);
assert_eq!(pic.panel_title(), "Title Scene");
```
