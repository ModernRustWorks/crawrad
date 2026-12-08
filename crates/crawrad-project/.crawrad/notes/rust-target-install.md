---
id: rust-target-install
kind: doc
target_file: src/rust_target.rs
line_hint: 65
author: 
created: 
title: "install"
tags: []
signature: "pub fn install (triple : & str) -> Result < () , String >"
---

Installs a target triple with rustup (#158).

# Errors

A phrase for the status bar.

# Examples

```rust
// It downloads, so it is not called in a test; the triple it is given
// always comes from `has` or `asked_for`, which are proved.
```
