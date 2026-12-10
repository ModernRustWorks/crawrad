---
id: conflict-conflicted-parse
kind: doc
target_file: src/conflict.rs
line_hint: 97
author: 
created: 
title: "Conflicted::parse"
tags: []
signature: "pub fn parse (text : & str) -> Conflicted"
---

Reads a file that a merge left markers in.

A file with no markers is ONE settled region holding all of it, so
parsing then settling gives the bytes back untouched.

# Examples

```rust
use crawrad_vcs::conflict::{Conflicted, Take};

let text = "a file\nwith no conflict\n";
assert_eq!(Conflicted::parse(text).take_all(Take::Ours), text);
```
