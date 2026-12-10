---
id: source-control-view-history
kind: doc
target_file: src/source_control.rs
line_hint: 775
author: 
created: 
title: "SourceControl::view_history"
tags: []
signature: "pub fn view_history (& self) -> Vec < HistoryParts >"
---

The history as the panel draws it, one tuple per row.

The short hash, the subject, and who wrote it how long ago.

The clock is read ONCE here and not once per row: a list whose first row and
last row were measured against different instants can say two different
things about the same commit.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

assert!(SourceControl::default().view_history().is_empty());
```
