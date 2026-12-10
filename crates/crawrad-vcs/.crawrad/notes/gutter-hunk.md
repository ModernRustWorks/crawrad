---
id: gutter-hunk
kind: doc
target_file: src/gutter.rs
line_hint: 43
author: 
created: 
title: "Hunk"
tags: []
signature: "pub struct Hunk"
---

One **run of lines the gutter marks together**.

A hunk is stated in WORKING lines, because that is what the editor is
drawing. [`Hunk::committed_lines`] is what the commit had in the same
place, which is the only way a [`Change::Removed`] hunk can say how much
went missing — it covers no line of its own.

# Examples

```rust
use crawrad_vcs::gutter::{Change, Diff};

let diff = Diff::between("one\nfour\n", "one\ntwo\nthree\nfour\n");
let hunk = diff.hunks()[0];
assert_eq!(hunk.change, Change::Added);
assert_eq!((hunk.start, hunk.lines), (2, 2));
```
