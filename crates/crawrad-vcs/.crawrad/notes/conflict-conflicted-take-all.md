---
id: conflict-conflicted-take-all
kind: doc
target_file: src/conflict.rs
line_hint: 121
author: 
created: 
title: "Conflicted::take_all"
tags: []
signature: "pub fn take_all (& self , take : Take) -> String"
---

The file with **every clash settled the same way**.

# Examples

```rust
use crawrad_vcs::conflict::{Conflicted, Take};

let file = Conflicted::parse("<<<<<<< HEAD\na\n=======\nb\n>>>>>>> t\nz\n");
assert_eq!(file.take_all(Take::Theirs), "b\nz\n");
```
