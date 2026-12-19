---
id: flow-doc-history-of
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "history_of"
tags: []
signature: "pub fn history_of(action_id : & str) -> Option < bool >"
---

Whether an action id is Undo (`Some(true)`), Redo (`Some(false)`) or neither.

The flow canvas answers Undo and Redo itself while it is the centre view.

# Examples

```rust
use crawrad_host::flow_doc::history_of;

assert_eq!(history_of("edit.undo"), Some(true));
assert_eq!(history_of("edit.redo"), Some(false));
assert_eq!(history_of("file.save"), None);
```
