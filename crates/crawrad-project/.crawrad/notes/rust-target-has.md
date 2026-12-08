---
id: rust-target-has
kind: doc
target_file: src/rust_target.rs
line_hint: 20
author: 
created: 
title: "has"
tags: []
signature: "pub fn has (listing : & str , triple : & str) -> bool"
---

Whether a `rustup target list` listing names a target triple (#158).

Reads the first word of each line, which answers both shapes rustup
prints: one triple per line with `--installed`, and `<triple>
(installed)` without it.

# Examples

```rust
use crawrad_project::rust_target::has;

assert!(has("wasm32-unknown-unknown\n", "wasm32-unknown-unknown"));
assert!(!has("wasm32-wasip1\n", "wasm32"));
```
