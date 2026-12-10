---
id: gutter-diff-removed-above
kind: doc
target_file: src/gutter.rs
line_hint: 136
author: 
created: 
title: "Diff::removed_above"
tags: []
signature: "pub fn removed_above (& self , line : usize) -> usize"
---

How many committed lines were **removed in the gap above a line**.

Zero when nothing was. One past the last line is where a removal at the
end of the file reports, which is the only gap with no line below it.

# Examples

```rust
use crawrad_vcs::gutter::Diff;

let diff = Diff::between("a\nb\nc\n", "a\nc\n");
assert_eq!(diff.removed_above(2), 1);
assert_eq!(diff.removed_above(1), 0);
```
