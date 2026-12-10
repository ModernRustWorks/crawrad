---
id: acp-registry-acpagententry-remember-in
kind: doc
target_file: src/acp_registry.rs
line_hint: 295
author: 
created: 
title: "remember_in"
tags: []
signature: "pub fn remember_in (& self , cfg : & mut crate :: AcpConfig)"
---

Writes down which agent this is, so the list can tell the agents apart.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json};

let agents = parse_registry_json(r#"{"agents":[{"id":"claude-acp","name":"Claude Agent",
    "description":"","authors":["Anthropic"],"license":"proprietary"}]}"#).unwrap();
let mut cfg = AcpConfig::default();
agents[0].remember_in(&mut cfg);
assert_eq!(cfg.agent_id, "claude-acp");
```
