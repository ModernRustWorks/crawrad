---
id: source-control-commitway-label
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "CommitWay::label"
tags: []
signature: "pub fn label (self) -> & 'static str"
---

What the menu row says.

The words of the reference, unchanged: a person who knows them from
another editor should not have to learn ours.

# Examples

```rust
use crawrad_host::source_control::CommitWay;
assert_eq!(CommitWay::Amend.label(), "Commit (Amend)");
```
