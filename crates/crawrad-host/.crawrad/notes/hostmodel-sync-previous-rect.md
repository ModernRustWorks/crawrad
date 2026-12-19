---
id: hostmodel-sync-previous-rect
kind: doc
target_file: src/lib.rs
line_hint: 444
author: 
created: 
title: "HostModel::sync_previous_rect"
tags: []
signature: "pub fn sync_previous_rect(& mut self)"
---

Updates `previous_rect` from the front document's root node.

# Examples

```rust
use crawrad_host::HostModel;

let mut host = HostModel::new();
host.sync_previous_rect();
assert_eq!(host.previous_rect(), None);
```
