---
id: source-control-row-of
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "row_of"
tags: []
signature: "pub fn row_of (change : & Change , group : Group) -> Option < FileRow >"
---

The row a change makes in one list, when it belongs there.

Where the three lists are decided, and the two cases a guess gets wrong
are here: a conflicted file is in the merge list and NOWHERE else,
however its two letters read; and a file both staged and edited again
is in two lists, because that is a real state of a repository and one
row would hide half of it.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
