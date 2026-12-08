---
id: rust-target-needs-install
kind: doc
target_file: src/rust_target.rs
line_hint: 31
author: 
created: 
title: "needs_install"
tags: []
signature: "pub fn needs_install (triple : & str) -> bool"
---

Whether the IDE should offer to install a target before building (#158).

False also means "cannot tell": a machine whose Rust came from a
distribution package has no rustup, and an offer to run `rustup target
add` there would be worse than the compiler's own error.

# Examples

```rust
// Reads the machine, so the proof is the host's own target, in
// `src/test/rust_target/test.rs`.
```
