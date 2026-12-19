---
id: flow-view-ref-selected
kind: doc
target_file: src/flow_view.rs
line_hint: 400
author: 
created: 
title: "CrawradFlowViewRef::selected"
tags: []
signature: "pub fn selected(&self, actions: &Actions) -> Option<usize>"
---

Returns the scene index from a single-click selection action.

# Examples

```rust,no_run
use makepad_widgets::Actions;
use crawrad_runtime_makepad::CrawradFlowViewRef;

fn check(view: &CrawradFlowViewRef, actions: &Actions) -> Option<usize> {
    view.selected(actions)
}
```
