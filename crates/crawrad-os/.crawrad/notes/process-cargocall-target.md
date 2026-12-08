---
id: process-cargocall-target
kind: doc
target_file: src/process.rs
line_hint: 102
author: 
created: 
title: "CargoCall::target"
tags: []
signature: "pub fn target (& self) -> Option < & str >"
---

The target triple this call builds for, when it names one (#158).

Both spellings cargo accepts, `--target x` and `--target=x`, because
whoever has to install that target before the build starts cannot guess
which one was written.

# Examples

```rust
use crawrad_os::process::CargoCall;

let call = CargoCall::new(["build", "--target", "wasm32-unknown-unknown"], ".");
assert_eq!(call.target(), Some("wasm32-unknown-unknown"));
assert_eq!(CargoCall::build("app", ".").target(), None);
```
