---
id: conflict-conflicted-clashes
kind: doc
target_file: src/conflict.rs
line_hint: 108
author: 
created: 
title: "Conflicted::clashes"
tags: []
signature: "pub fn clashes (& self) -> Vec < & Clash >"
---

**Every clash**, in the order they are in the file.

# Examples

```rust
use crawrad_vcs::conflict::Conflicted;

assert_eq!(Conflicted::parse("quiet\n").clashes().len(), 0);
```
