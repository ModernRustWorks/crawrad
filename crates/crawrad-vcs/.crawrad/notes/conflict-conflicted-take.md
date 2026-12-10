---
id: conflict-conflicted-take
kind: doc
target_file: src/conflict.rs
line_hint: 126
author: 
created: 
title: "Conflicted::take"
tags: []
signature: "pub fn take (& self , which : usize , take : Take) -> String"
---

**The file with ONE clash settled**, the others left as they are.

A clash the file does not have changes nothing: an editor whose button
fires twice must not corrupt the file on the second press.

# Examples

```rust
use crawrad_vcs::conflict::{Conflicted, Take};

let text = "<<<<<<< HEAD\na\n=======\nb\n>>>>>>> side\n";
let file = Conflicted::parse(text);
assert_eq!(file.take(0, Take::Ours), "a\n");
assert_eq!(file.take(9, Take::Ours), text, "there is no tenth clash");
```
