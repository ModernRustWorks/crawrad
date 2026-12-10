---
id: conflict-conflicted-is-conflicted
kind: doc
target_file: src/conflict.rs
line_hint: 119
author: 
created: 
title: "Conflicted::is_conflicted"
tags: []
signature: "pub fn is_conflicted (& self) -> bool"
---

Whether the merge left anything for the person to decide.

# Examples

```rust
use crawrad_vcs::conflict::Conflicted;

assert!(!Conflicted::parse("quiet\n").is_conflicted());
```
