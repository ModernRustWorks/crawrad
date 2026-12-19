---
id: flow-view-edit
kind: doc
target_file: src/lib.rs
line_hint: 41
author: 
created: 
title: "FlowEdit"
tags: []
signature: "pub enum FlowEdit"
---

Pure edit intent emitted by the flow canvas widget and applied by the host.

# Examples

```rust
use crawrad_flow_view::FlowEdit;

let edit = FlowEdit::Move(0, 120.0, 80.0);
assert_eq!(edit, FlowEdit::Move(0, 120.0, 80.0));
```
