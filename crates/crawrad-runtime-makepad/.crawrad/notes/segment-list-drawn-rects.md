---
id: segment-list-drawn-rects
kind: doc
target_file: src/segment_list.rs
line_hint: 1
author: 
created: 
title: "drawn_rects"
tags: []
signature: "pub fn drawn_rects (cx : & Cx , list : & PortalListRef , count : usize , captured : & [(usize , Rect)] ,) -> Vec < (usize , [f64 ; 4]) >"
---

Where each row of a panel's list was drawn, for an MCP read.

Two answers, and the first is the one to trust: a widget that recorded its
rows while drawing already knows, and a row that scrolled out of sight has no
rectangle at all. Only when nothing was recorded does this walk the list and
ask it, which is what a panel that has not been drawn yet needs.

It lives here because the same twenty lines were written out in more than one
panel of the shell, and because it is geometry: the shell is not where this
has to be read.

# Examples

```rust
// Used by the Notes and Source Control panels (`crawrad-ide`).
```
