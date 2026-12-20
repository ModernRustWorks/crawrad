---
id: cargo-tool-why-it-failed
kind: doc
target_file: src/cargo_tool.rs
line_hint: 62
author: 
created: 
title: "why_it_failed"
tags: []
signature: "pub fn why_it_failed (diagnostics : & [Value] , output : & str) -> String"
---

Why a cargo command failed, as the text an MCP client reads.

MCP clients read the answer's text, not its JSON data: without this an
agent saw only "exit code 101". Up to 20 compiler diagnostics (errors
first, then warnings, then "... and N more"); with no compiler error, the
output lines that matter (panics, FAILED, errors), at most 30.

# Examples

```rust
use crawrad_mcp::cargo_tool::why_it_failed;
use serde_json::json;

let d = [json!({"level": "error", "file": "src/a.rs", "line": 3, "column": 5, "message": "boom"})];
assert_eq!(why_it_failed(&d, ""), "src/a.rs:3:5: error: boom");
```
