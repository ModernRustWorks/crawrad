---
id: source-control-tracking
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::tracking"
tags: []
signature: "pub fn tracking (& self) -> Option < String >"
---

How far the branch is from its upstream, in words.

Nothing when there is no upstream, when the branch has no commit yet, or
when it is level: a panel that says "0 ahead, 0 behind" spends a line to
say nothing.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
