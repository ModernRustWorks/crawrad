---
id: game-problem-is-warning
kind: doc
target_file: src/validate.rs
line_hint: 55
author: 
created: 
title: "Problem::is_warning"
tags: []
signature: "pub fn is_warning(&self) -> bool"
---

Returns `true` when this problem is a non-blocking warning.

# Examples

```rust
use crawrad_game::Problem;

let w = Problem::UnreachableScene { scene: "Secret".to_string() };
assert!(w.is_warning());
```
