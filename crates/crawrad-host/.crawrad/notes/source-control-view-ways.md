---
id: source-control-view-ways
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::view_ways"
tags: []
signature: "pub fn view_ways (& self) -> Vec < (String , String , bool) >"
---

The menu of ways to commit, ready to paint.

A row is enabled only when it is wired AND nothing is in its way: the
view asks no questions and decides nothing.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
