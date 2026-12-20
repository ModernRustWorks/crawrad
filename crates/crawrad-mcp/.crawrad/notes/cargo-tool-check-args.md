---
id: cargo-tool-check-args
kind: doc
target_file: src/cargo_tool.rs
line_hint: 28
author: 
created: 
title: "check_args"
tags: []
signature: "pub fn check_args () -> & 'static [& 'static str]"
---

The argument list of `build.check` and `build.get_diagnostics`.

`--all-targets`: an error in a test or an example is an error too. Without
it the tools answered "0 diagnostics" while `cargo test` failed.

# Examples

```rust
use crawrad_mcp::cargo_tool::check_args;

assert!(check_args().contains(&"--all-targets"));
```
