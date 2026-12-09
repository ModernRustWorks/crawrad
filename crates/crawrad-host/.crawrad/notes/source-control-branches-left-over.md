---
id: source-control-branches-left-over
kind: doc
target_file: src/source_control.rs
line_hint: 590
author: 
created: 
title: "SourceControl::branches_left_over"
tags: []
signature: "pub fn branches_left_over (& self) -> String"
---

What the menu says about the branches it had no room for.

Empty when there are none. It exists because a menu that silently stops at
its last row looks like a repository with exactly that many branches, and the
person stops looking for the one that is missing.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

assert_eq!(SourceControl::default().branches_left_over(), "");
```
