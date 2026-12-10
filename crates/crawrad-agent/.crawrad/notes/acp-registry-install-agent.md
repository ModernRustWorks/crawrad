---
id: acp-registry-install-agent
kind: doc
target_file: src/acp_registry.rs
line_hint: 1071
author: 
created: 
title: "install_agent"
tags: []
signature: "pub fn install_agent (agent : & AcpAgentEntry , cfg : & mut crate :: AcpConfig) -> AgentClickResult"
---

Puts an agent on the shelf, saying so, or saying what is missing.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::{AgentClickResult, install_agent, parse_registry_json}};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { installed: Vec::new(), ..Default::default() };
// No download to wait for, so it lands on the shelf at once.
assert!(matches!(install_agent(&agents[0], &mut cfg), AgentClickResult::Installed(_)));
assert!(cfg.installed.iter().any(|id| id == "a"));
```
