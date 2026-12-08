---
id: source-control-view-head
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::view_head"
tags: []
signature: "pub fn view_head (& self) -> HeadParts"
---

The head of the panel, ready to paint.

One call, so the view cannot paint a Commit button enabled and a reason
for it being disabled at the same time: both come out of the same
`blocked`.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
