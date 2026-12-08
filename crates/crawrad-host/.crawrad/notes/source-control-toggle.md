---
id: source-control-toggle
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::toggle"
tags: []
signature: "pub fn toggle (& mut self , group : Group)"
---

Folds a list away, or opens it again.

The fold survives a refresh, because git answering again is not the
person changing their mind about what they wanted to see.

# Examples

```rust
// Proved in `src/test/source_control/test.rs`.
```
