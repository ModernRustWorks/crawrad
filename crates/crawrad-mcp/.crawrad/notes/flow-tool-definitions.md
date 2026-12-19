---
id: flow-tool-definitions
kind: doc
target_file: src/flow_tool.rs
line_hint: 12
author: 
created: 
title: "definitions"
tags: []
signature: "pub fn definitions() -> Vec < ToolDefinition >"
---

Returns the MCP tool definitions for `flow.*` operations in catalogue order.

# Examples

```rust
use crawrad_mcp::flow_tool::definitions;

let defs = definitions();
assert_eq!(defs.len(), 11);
assert_eq!(defs[0].name, "flow.add_scene");
```
