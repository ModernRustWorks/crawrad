---
id: source-control-nothing-in-history
kind: doc
target_file: src/source_control.rs
line_hint: 815
author: 
created: 
title: "SourceControl::nothing_in_history"
tags: []
signature: "pub fn nothing_in_history (& self) -> String"
---

The one sentence that replaces the list when there is no list.

A repository before its first commit is not an error and not an empty box
either: there is something true to say about it.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

assert_eq!(
    SourceControl::default().nothing_in_history(),
    "nothing has been committed yet"
);
```
