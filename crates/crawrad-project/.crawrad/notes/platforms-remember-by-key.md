---
id: platforms-remember-by-key
kind: doc
target_file: src/platforms.rs
line_hint: 215
author: 
created: 
title: "remember_by_key"
tags: []
signature: "pub fn remember_by_key (member : & Path , key : & str) -> Result < () , String >"
---

Remembers the platform a project builds for, given the word a caller used.

The word arrives in an argument (`project.run` with `platform`), so being
wrong is ordinary and the refusal names the words that exist.

# Errors

A phrase for the status bar: a word that is not a platform, or a platform
this project does not build for.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::remember_by_key;

let err = remember_by_key(Path::new("no-such-folder"), "holodeck").unwrap_err();
assert!(err.contains("desktop"));
```
