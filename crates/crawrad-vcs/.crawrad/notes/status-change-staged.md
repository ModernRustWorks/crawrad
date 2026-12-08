---
id: status-change-staged
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "Change::staged"
tags: []
signature: "pub fn staged (& self) -> bool"
---

Whether anything about this file is staged for the next commit.

A conflicted file is never staged, however its letters read: offering
to commit it would be offering to commit the conflict markers.

# Examples

```rust
// Proved on measured git output in `src/test/status/test.rs`.
```
