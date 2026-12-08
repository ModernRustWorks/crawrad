---
id: source-control-baseline
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::baseline"
tags: []
signature: "pub fn baseline (& self , file : & Path) -> Option < String >"
---

What the editor's change bars measure against: the committed file.

Nothing when the file is outside this repository, when it has never
been committed, or when there is no repository at all -- and nothing is
the right answer for all three, because the bars then keep the baseline
they already had.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
