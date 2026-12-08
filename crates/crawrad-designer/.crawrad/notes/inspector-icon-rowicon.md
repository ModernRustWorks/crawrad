---
id: inspector-icon-rowicon
kind: doc
target_file: src/inspector_icon.rs
line_hint: 22
author: 
created: 
title: "RowIcon"
tags: []
signature: "pub enum RowIcon"
---

What a row of the Inspector shows in its gutter (#194).

These four were CODE POINTS of `codicon.ttf`, a second font set beside
`Chrome`, which is why they outlived the first migration (#181). They are
names now, and the IDE turns a name into a drawing from the one strip, so
nothing here knows what a font is.

The enum lives in this crate and the mapping lives in the IDE because
`crawrad-project`, where `Chrome` is, depends on `crawrad-actions`, which
depends on this one: pointing at it from here would close a cycle.

# Examples

```rust
use crawrad_designer::inspector_icon::{ALL, RowIcon};

assert!(ALL.contains(&RowIcon::FoldOpen));
```
