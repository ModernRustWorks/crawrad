---
id: flow-tool-run
kind: doc
target_file: src/flow_tool.rs
line_hint: 21
author: 
created: 
title: "run"
tags: []
signature: "pub fn run(doc : Option < & mut FlowDoc > , name : & str , args : & Value) -> Option < Answer >"
---

Runs one `flow.*` MCP tool on `doc`; `None` for any other tool.

# Errors

Returns an error if no `.crawflow` is open, an argument is missing or invalid, or the edit fails.

# Examples

```rust
use crawrad_host::flow_tool::run;
use serde_json::json;

assert!(run(None, "view.get_flow", &json!({})).is_none());
```
