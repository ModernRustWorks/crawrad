---
id: flow-tool-result
kind: doc
target_file: src/flow_tool.rs
line_hint: 138
author: 
created: 
title: "result"
tags: []
signature: "pub fn result(_name : & str , answer : Result < serde_json :: Value , String >) -> (crate :: protocol :: ToolCallResult , & 'static str)"
---

Wraps a `flow.*` tool answer into an MCP `ToolCallResult` and audit status.

# Examples

```rust
use crawrad_mcp::flow_tool::result;
use serde_json::json;

let (_res, status) = result("flow.undo", Ok(json!({ "start": "Title" })));
assert_eq!(status, "applied");
```
