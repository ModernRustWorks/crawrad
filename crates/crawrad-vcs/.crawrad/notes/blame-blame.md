---
id: blame-blame
kind: doc
target_file: src/blame.rs
line_hint: 43
author: 
created: 
title: "Blame"
tags: []
signature: "pub struct Blame"
---

Who last touched **each line of one file**.

The commits are held once and the lines point at them: a four thousand
line file touched by twelve commits keeps twelve, not four thousand.

# Examples

```rust
use crawrad_vcs::blame::Blame;

let blame = Blame::parse("");
assert_eq!(blame.lines(), 0);
assert_eq!(blame.commits(), 0);
```
