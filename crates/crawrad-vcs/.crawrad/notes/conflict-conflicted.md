---
id: conflict-conflicted
kind: doc
target_file: src/conflict.rs
line_hint: 35
author: 
created: 
title: "Conflicted"
tags: []
signature: "pub struct Conflicted"
---

What the person's merge left in the file, in order.

# Examples

```rust
use crawrad_vcs::conflict::Conflicted;

let calm = Conflicted::parse("nothing happened here\n");
assert!(!calm.is_conflicted());
assert_eq!(calm.clashes().len(), 0);
```
