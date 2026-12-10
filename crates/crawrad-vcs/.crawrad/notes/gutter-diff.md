---
id: gutter-diff
kind: doc
target_file: src/gutter.rs
line_hint: 67
author: 
created: 
title: "Diff"
tags: []
signature: "pub struct Diff"
---

What the **open file looks like against its last commit**.

Built once per comparison and asked per line, which is the order the
editor needs: it draws rows, and for each row it has one question.

# Examples

```rust
use crawrad_vcs::gutter::Diff;

assert!(Diff::between("one\ntwo\n", "one\ntwo\n").is_clean());
```
