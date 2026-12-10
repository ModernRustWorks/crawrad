---
id: acp-registry-mcp-install-agent
kind: doc
target_file: src/acp_registry.rs
line_hint: 1079
author: 
created: 
title: "mcp_install_agent"
tags: []
signature: "pub fn mcp_install_agent (id : & str , cfg : & mut crate :: AcpConfig ,) -> Result < Option < (String , std :: sync :: mpsc :: Receiver < InstallEnding >) > , String >"
---

MCP tool handler for `acp.install_agent`.

# Errors

Returns an error if the agent is not found or has no binary distribution.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::mcp_install_agent};

let mut cfg = AcpConfig::default();
// An id the registry does not carry is refused, and says which one.
let err = mcp_install_agent("no-such-agent", &mut cfg).unwrap_err();
assert!(err.contains("no-such-agent"), "{err}");
```
