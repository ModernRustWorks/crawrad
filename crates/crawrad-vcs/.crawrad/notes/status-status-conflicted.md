---
id: status-status-conflicted
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "Status::conflicted"
tags: []
signature: "pub fn conflicted (& self) -> Vec < & Change >"
---

The files a merge left with both sides in them.

# Examples

```rust
use crawrad_vcs::status::parse;

assert!(parse("# branch.head main").conflicted().is_empty());
```
