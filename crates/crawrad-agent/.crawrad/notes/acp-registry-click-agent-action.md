---
id: acp-registry-click-agent-action
kind: doc
target_file: src/acp_registry.rs
line_hint: 973
author: 
created: 
title: "click_agent_action"
tags: []
signature: "pub fn click_agent_action (agent : & AcpAgentEntry , cfg : & mut crate :: AcpConfig) -> AgentClickResult"
---

Toggles whether an agent is on the shelf, saying what it just did.

# Examples

```rust
use crawrad_agent::{AcpAgentEntry, AcpConfig};
use crawrad_agent::acp_registry::{AgentClickResult, click_agent_action};

let entry = AcpAgentEntry {
    id: "test".to_string(),
    name: "Test".to_string(),
    version: None,
    author: "Test".to_string(),
    badge: "official".to_string(),
    description: "Test".to_string(),
    package_cmd: "test".to_string(),
    transport: "stdio".to_string(),
    provider_key: "test".to_string(),
    default_model: "auto".to_string(),
    supported_models: Vec::new(),
    tags: Vec::new(),
    repository: None,
    website: None,
    distribution: None,
};
// The card's one button is a TOGGLE of the shelf, and only of the shelf.
let mut cfg = AcpConfig { installed: Vec::new(), ..Default::default() };
assert!(matches!(click_agent_action(&entry, &mut cfg), AgentClickResult::Installed(_)));
assert!(cfg.installed.iter().any(|id| id == "test"));
assert!(matches!(click_agent_action(&entry, &mut cfg), AgentClickResult::Removed(_)));
assert!(cfg.installed.is_empty());
```
