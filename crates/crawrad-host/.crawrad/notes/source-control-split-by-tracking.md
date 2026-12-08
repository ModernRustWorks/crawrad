---
id: source-control-split-by-tracking
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::split_by_tracking"
tags: []
signature: "pub fn split_by_tracking (& self , paths : & [String]) -> (Vec < String > , Vec < String >)"
---

Splits paths into the ones git tracks and the ones it has never seen.

By what git last said, not by what is on disk: the panel acts on the
list it is showing.

Discarding needs the split because git has two answers: `restore` for a
tracked file, `clean` for a new one -- and `restore` refuses the whole
call when one untracked path is in it.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
