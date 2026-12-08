---
id: status-read
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "read"
tags: []
signature: "pub fn read (root : & Path) -> Result < Status , String >"
---

What git says about the repository at a path (#153).

# Errors

A phrase for the status bar: git missing, or the folder not a repository.

# Examples

```rust
// It runs git; see `src/test/status/test.rs`.
```
