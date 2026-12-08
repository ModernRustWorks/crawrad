---
id: source-control-nothing-to-show
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::nothing_to_show"
tags: []
signature: "pub fn nothing_to_show (& self) -> Option < String >"
---

The one sentence the panel shows when there is no list to draw.

Three cases, and each gets its own sentence: no repository, nothing
committed yet, and nothing changed. An empty panel with no words is the
same screen as a broken one.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
