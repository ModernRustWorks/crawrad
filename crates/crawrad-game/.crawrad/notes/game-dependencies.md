---
id: game-dependencies
kind: doc
target_file: src/emit.rs
line_hint: 16
author: 
created: 
title: "dependencies"
tags: []
signature: "pub fn dependencies() -> &'static [&'static str]"
---

Cargo dependencies required by a generated Makepad game project.

# Examples

```rust
use crawrad_game::dependencies;

assert!(dependencies().contains(&"makepad-widgets"));
```
