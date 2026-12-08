---
id: source-control-keep
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::keep"
tags: []
signature: "pub fn keep (& mut self)"
---

Drops the question, keeping the files.

The answer that changes nothing still has to be reachable, or the
question is a trap.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
