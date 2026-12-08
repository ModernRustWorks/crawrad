---
id: source-control-blocked-for
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::blocked_for"
tags: []
signature: "pub fn blocked_for (& self , way : CommitWay) -> Option < Blocked >"
---

Why that way of committing cannot be pressed, or nothing when it can.

Amending carries the last commit's content, so an empty index is not in
its way: rewording is a real use of it. Everything else blocks both the
same.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
