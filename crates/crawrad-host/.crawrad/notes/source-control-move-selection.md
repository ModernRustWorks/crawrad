---
id: source-control-move-selection
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::move_selection"
tags: []
signature: "pub fn move_selection (& mut self , by : i64)"
---

Moves the selection by drawn lines, stopping at the ends.

Drawn lines, not files: the headings are selectable, because they carry
buttons of their own and the keyboard has to reach them.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
