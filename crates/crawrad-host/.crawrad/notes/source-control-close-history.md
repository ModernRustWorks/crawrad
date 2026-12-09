---
id: source-control-close-history
kind: doc
target_file: src/source_control.rs
line_hint: 762
author: 
created: 
title: "SourceControl::close_history"
tags: []
signature: "pub fn close_history (& mut self)"
---

Closes the history, keeping what was read.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
panel.close_history();
assert!(!panel.history_open);
```
