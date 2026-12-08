---
id: status-status-dirty
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "Status::dirty"
tags: []
signature: "pub fn dirty (& self) -> bool"
---

Whether there is anything at all to commit or to clean up.

# Examples

```rust
use crawrad_vcs::status::parse;

assert!(!parse("# branch.head main").dirty());
```
