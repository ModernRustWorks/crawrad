---
id: flow-view-ref-edit
kind: doc
target_file: src/flow_view.rs
line_hint: 515
author: 
created: 
title: "CrawradFlowViewRef::edit"
tags: []
signature: "pub fn edit(& self , actions : & Actions) -> Option < FlowEdit >"
---

Returns the flow edit intent emitted by a button, rename, or box drag.

# Examples

```rust,no_run
use makepad_widgets::Actions;
use crawrad_flow_view::FlowEdit;
use crawrad_runtime_makepad::CrawradFlowViewRef;

fn check(view: &CrawradFlowViewRef, actions: &Actions) -> Option<FlowEdit> {
    view.edit(actions)
}
```
