---
id: source-control-committed-side
kind: doc
target_file: src/source_control.rs
line_hint: 700
author: 
created: 
title: "SourceControl::committed_side"
tags: []
signature: "pub fn committed_side (& self , file : & Path) -> Option < (String , Option < u64 >) >"
---

The committed side of a file, ready to be compared.

Its text, and when that commit was made.

This is what a click on a row in the panel opens against the working file.
It differs from [`baseline`](source-control-baseline) on purpose in the one
case that matters here: a file the commit does not have comes back as an
EMPTY side rather than as nothing, because every line of a new file is an
added line, and that is a diff — while a change bar with no baseline has
nothing to draw and must keep the one it had.

Nothing only when there is no repository, or when the file is outside it:
there is then no commit to compare against at all.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
