---
id: conflict-clash
kind: doc
target_file: src/conflict.rs
line_hint: 52
author: 
created: 
title: "Clash"
tags: []
signature: "pub struct Clash"
---

**The two versions of one stretch**, and what was there before.

Each side is raw text with its line endings, so taking one puts the file
back together without touching a byte of it.

# Examples

```rust
use crawrad_vcs::conflict::Conflicted;

let file = Conflicted::parse("<<<<<<< HEAD\nmine\n=======\nyours\n>>>>>>> side\n");
let clash = &file.clashes()[0];
assert_eq!(clash.ours, "mine\n");
assert_eq!(clash.theirs, "yours\n");
assert_eq!(clash.ours_label, "HEAD");
assert_eq!(clash.base, None);
```
