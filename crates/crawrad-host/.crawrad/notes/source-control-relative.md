---
id: source-control-relative
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::relative"
tags: []
signature: "pub fn relative (& self , file : & Path) -> Option < String >"
---

A path as git writes it: relative to the root, with forward slashes.

The separator is not cosmetic: `git show HEAD:src.rs` finds nothing
on Windows, and finding nothing is indistinguishable from a file that
was never committed.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
