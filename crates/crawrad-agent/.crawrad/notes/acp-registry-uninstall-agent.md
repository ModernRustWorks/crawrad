---
id: acp-registry-uninstall-agent
kind: doc
target_file: src/acp_registry.rs
line_hint: 1100
author: 
created: 
title: "uninstall_agent"
tags: []
signature: "pub fn uninstall_agent (agent : & AcpAgentEntry , cfg : & mut crate :: AcpConfig) -> AgentClickResult"
---

Takes an agent off the shelf, and its downloaded binary off the disk.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::{AgentClickResult, install_agent, uninstall_agent, parse_registry_json}};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { installed: Vec::new(), ..Default::default() };
install_agent(&agents[0], &mut cfg);
assert!(matches!(uninstall_agent(&agents[0], &mut cfg), AgentClickResult::Removed(_)));
assert!(cfg.installed.is_empty());
```
