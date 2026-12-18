---
id: game-problem
kind: doc
target_file: src/validate.rs
line_hint: 11
author: 
created: 
title: "Problem"
tags: []
signature: "pub enum Problem"
---

A validation error or warning found in a `Flow`.

# Examples

```rust
use crawrad_game::Problem;

let p = Problem::MissingStart;
assert!(!p.is_warning());
```
