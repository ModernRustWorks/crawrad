---
id: flow-view-action
kind: doc
target_file: src/flow_view.rs
line_hint: 112
author: 
created: 
title: "FlowViewAction"
tags: []
signature: "pub enum FlowViewAction"
---

User actions emitted by `CrawradFlowView`.

# Examples

```rust
use crawrad_runtime_makepad::FlowViewAction;

let action = FlowViewAction::Selected(0);
assert_eq!(action, FlowViewAction::Selected(0));
```
