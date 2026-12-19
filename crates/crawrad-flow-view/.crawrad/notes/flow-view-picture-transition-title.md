---
id: flow-view-picture-transition-title
kind: doc
target_file: src/lib.rs
line_hint: 112
author: 
created: 
title: "FlowPicture::transition_title"
tags: []
signature: "pub fn transition_title(& self) -> String"
---

Title `"Transition <From> → <To>"` for `selected_arrow`, or empty.

# Examples

```rust
use crawrad_flow_view::{FlowArrow, FlowNode, FlowPicture};

let pic = FlowPicture {
    nodes: vec![
        FlowNode { title: "Title".into(), ..Default::default() },
        FlowNode { title: "Play".into(), ..Default::default() },
    ],
    arrows: vec![FlowArrow { from: 0, to: 1, ..Default::default() }],
    selected_arrow: Some(0),
    ..Default::default()
};
assert_eq!(pic.transition_title(), "Transition Title → Play");
```
