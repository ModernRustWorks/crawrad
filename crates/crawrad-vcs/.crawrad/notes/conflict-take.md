---
id: conflict-take
kind: doc
target_file: src/conflict.rs
line_hint: 74
author: 
created: 
title: "Take"
tags: []
signature: "pub enum Take"
---

Which **way out of a clash** the person chose.

# Examples

```rust
use crawrad_vcs::conflict::{Conflicted, Take};

let file = Conflicted::parse("<<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side\n");
assert_eq!(file.take(0, Take::Ours), "mine\n");
assert_eq!(file.take(0, Take::Theirs), "yours\n");
assert_eq!(file.take(0, Take::Both), "mine\nyours\n");
```
