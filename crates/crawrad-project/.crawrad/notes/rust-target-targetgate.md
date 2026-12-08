---
id: rust-target-targetgate
kind: doc
target_file: src/rust_target.rs
line_hint: 344
author: 
created: 
title: "TargetGate"
tags: []
signature: "pub struct TargetGate"
---

How the IDE gets a target onto the machine (#158).

A field rather than two direct calls, so a test can exercise the whole
Run path -- including the line the person reads while rustup works --
without downloading a target.

# Examples

```rust
use crawrad_project::rust_target::TargetGate;

let gate = TargetGate {
    missing: |_| false,
    install: |_, _| Ok(()),
};
assert!(!(gate.missing)("wasm32-unknown-unknown"));
```
