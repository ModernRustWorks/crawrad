---
id: flow-view-picture-route-arrows
kind: doc
target_file: src/lib.rs
line_hint: 129
author: 
created: 
title: "FlowPicture::route_arrows"
tags: []
signature: "pub fn route_arrows(& mut self)"
---

Recomputes every arrow's polyline and label position from current node rects.

# Examples

```rust
use crawrad_flow_view::{FlowArrow, FlowNode, FlowPicture, FlowRect};

let mut pic = FlowPicture {
    nodes: vec![
        FlowNode { rect: FlowRect { x: 0.0, y: 0.0, w: 100.0, h: 60.0 }, ..Default::default() },
        FlowNode { rect: FlowRect { x: 200.0, y: 0.0, w: 100.0, h: 60.0 }, ..Default::default() },
    ],
    arrows: vec![FlowArrow { from: 0, to: 1, label: "Go".into(), ..Default::default() }],
    ..Default::default()
};
pic.route_arrows();
assert_eq!(pic.arrows[0].points, vec![(100.0, 30.0), (200.0, 30.0)]);
```
