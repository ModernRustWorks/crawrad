---
id: source-control-view-rows
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::view_rows"
tags: []
signature: "pub fn view_rows (& self) -> Vec < RowParts >"
---

Every drawn line, ready to paint.

The last two fields are what each row OFFERS, decided here: a staged
row shows a minus instead of a plus, and only an unstaged row offers a
Discard -- what is staged is unstaged first, which is one click and the
reversible one, and a conflicted file is resolved rather than thrown
away.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
