---
id: source-control-at
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::at"
tags: []
signature: "pub fn at (& self , at : usize) -> Option < Line >"
---

The drawn line at that index.

Every gesture from the panel arrives as the index of a drawn line,
because that is what the view has: this is where an index becomes a
heading or a file again.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
