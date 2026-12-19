---
id: flow-view-ref-open
kind: doc
target_file: src/flow_view.rs
line_hint: 410
author: 
created: 
title: "CrawradFlowViewRef::open"
tags: []
signature: "pub fn open(&self, actions: &Actions) -> Option<(usize, Option<String>)>"
---

The scene, and the event handler if one was double-clicked, to open.

# Examples

```rust,no_run
use makepad_widgets::Actions;
use crawrad_runtime_makepad::CrawradFlowViewRef;

fn check(view: &CrawradFlowViewRef, actions: &Actions) -> Option<(usize, Option<String>)> {
    view.open(actions)
}
```
