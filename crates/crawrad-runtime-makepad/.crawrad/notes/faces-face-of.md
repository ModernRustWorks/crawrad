---
id: faces-face-of
kind: doc
target_file: src/faces.rs
line_hint: 1
author: 
created: 
title: "Face::of"
tags: []
signature: "pub fn of (bold : bool , italic : bool) -> Self"
---

The face a `Font` with these two flags asks for.

# Examples

```rust
use crawrad_runtime_makepad::faces::Face;

assert_eq!(Face::of(true, false), Face::Bold);
assert_eq!(Face::of(true, true), Face::BoldItalic);
```
