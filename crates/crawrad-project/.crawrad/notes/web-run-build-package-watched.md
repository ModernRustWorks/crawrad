---
id: web-run-build-package-watched
kind: doc
target_file: src/web_run.rs
line_hint: 132
author: 
created: 
title: "build_package_watched"
tags: []
signature: "pub fn build_package_watched (root : & Path , package : & str , watch : & mut dyn FnMut (Step < '_ >) , stopped : & dyn Fn () -> bool) -> Result < PathBuf , String >"
---

Builds the page, telling `watch` every step as it happens (#159).

# Errors

A phrase for the status bar, with the compiler's own report under it.

# Examples

```rust
// It builds for wasm32, so the proof is the expensive gate
// `gate_multi_platform_builds_both`.
```
