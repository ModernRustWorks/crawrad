---
id: cargo-tool-non-json-output
kind: doc
target_file: src/cargo_tool.rs
line_hint: 33
author: 
created: 
title: "non_json_output"
tags: []
signature: "pub fn non_json_output (stdout : & [u8]) -> String"
---

The lines of cargo's stdout that are not JSON messages.

`cargo test --message-format=json` mixes the compiler's JSON with the test
harness's own text; this keeps the text, where a failing test says why.

# Examples

```rust
use crawrad_mcp::cargo_tool::non_json_output;

let out = b"{\"reason\":\"build-finished\"}\ntest a ... FAILED\n";
assert_eq!(non_json_output(out), "test a ... FAILED");
```
