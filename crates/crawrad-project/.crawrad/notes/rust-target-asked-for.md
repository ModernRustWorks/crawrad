---
id: rust-target-asked-for
kind: doc
target_file: src/rust_target.rs
line_hint: 42
author: 
created: 
title: "asked_for"
tags: []
signature: "pub fn asked_for (build_output : & str) -> Option < String >"
---

The target the compiler itself said was missing, if it said so (#158).

Reads the three words that carry the triple in rustc's help line, so a
build that fails for this reason can offer the fix even when the check
before it answered "cannot tell".

# Examples

```rust
use crawrad_project::rust_target::asked_for;

let help = "= help: consider downloading the target with `rustup target add wasm32-wasip1`\n";
assert_eq!(asked_for(help).as_deref(), Some("wasm32-wasip1"));
```
