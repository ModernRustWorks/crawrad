---
id: cargo-tool-run-args
kind: doc
target_file: src/cargo_tool.rs
line_hint: 19
author: 
created: 
title: "run_args"
tags: []
signature: "pub fn run_args (command : & str , release : bool) -> Vec < String >"
---

The argument list `project.build` gives cargo.

It always asks for `--message-format=json`, so the answer can name each
compiler error instead of only an exit code.

# Examples

```rust
use crawrad_mcp::cargo_tool::run_args;

assert_eq!(run_args("test", true), ["test", "--message-format=json", "--release"]);
```
