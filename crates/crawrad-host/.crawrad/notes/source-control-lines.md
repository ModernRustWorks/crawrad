---
id: source-control-lines
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::lines"
tags: []
signature: "pub fn lines (& self) -> Vec < Line >"
---

Everything the panel draws, top to bottom.

A list with no files is not drawn at all, heading included: there is
nothing to say about it, and three empty headings above one changed file
read as a form rather than a list.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
