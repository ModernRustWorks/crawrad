---
id: status-status
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "Status"
tags: []
signature: "pub struct Status"
---

What the repository looks like right now (#153).

# Examples

```rust
use crawrad_vcs::status::Status;

assert!(!Status::default().dirty());
```
