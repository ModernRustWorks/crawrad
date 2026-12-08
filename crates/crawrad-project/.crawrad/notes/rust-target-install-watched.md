---
id: rust-target-install-watched
kind: doc
target_file: src/rust_target.rs
line_hint: 90
author: 
created: 
title: "install_watched"
tags: []
signature: "pub fn install_watched (triple : & str , watch : & mut dyn FnMut (& str)) -> Result < () , String >"
---

Installs a target, giving each line rustup writes as it writes it (#158).

A target is tens of megabytes and rustup says what it is doing while it
fetches; passing those lines on is what lets the Run card show the
download instead of a frozen sentence.

# Errors

A phrase for the status bar.

# Examples

```rust
// It downloads, so it is not called in a test: the Run paths take it
// through a `TargetGate`, which a test replaces.
```
