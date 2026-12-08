---
id: source-control-filerow-staged
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "FileRow::staged"
tags: []
signature: "pub fn staged (& self) -> bool"
---

Whether this row is part of the next commit.

It is a question about the ROW, not about the file: the same file can
have a staged row and an unstaged one at the same time.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
