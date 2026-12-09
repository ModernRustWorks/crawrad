---
id: source-control-history-view
kind: doc
target_file: src/source_control.rs
line_hint: 764
author: 
created: 
title: "SourceControl::history_view"
tags: []
signature: "pub fn history_view (& self) -> (Vec < HistoryParts > , String , bool)"
---

Everything the drawn history needs, in one answer.

The rows, the sentence under them, and whether it is open.

The CHOICE between the two sentences is made here and not in the shell: a
history with no rows has nothing left over to report, and a list that stops at
twelve has nothing missing to apologise for. Only one of them can be true, and
which one is a fact about the model.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let (rows, note, open) = SourceControl::default().history_view();
assert!(rows.is_empty());
assert_eq!(note, "nothing has been committed yet");
assert!(!open);
```
