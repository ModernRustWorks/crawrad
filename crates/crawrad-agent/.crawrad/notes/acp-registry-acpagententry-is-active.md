---
id: acp-registry-acpagententry-is-active
kind: doc
target_file: src/acp_registry.rs
line_hint: 245
author: 
created: 
title: "AcpAgentEntry::is_active"
tags: []
signature: "pub fn is_active (& self , cfg : & crate :: AcpConfig) -> bool"
---

Tells whether this entry is the agent that is in use right now.

# Examples

```rust
use crawrad_agent::{AcpAgentEntry, AcpConfig};

let entry = AcpAgentEntry {
    id: "test".to_string(),
    name: "Test".to_string(),
    version: None,
    author: "Test".to_string(),
    badge: "official".to_string(),
    description: "Test".to_string(),
    package_cmd: "test-cmd".to_string(),
    transport: "stdio".to_string(),
    provider_key: "test".to_string(),
    default_model: "auto".to_string(),
    supported_models: Vec::new(),
    tags: Vec::new(),
    repository: None,
    website: None,
    distribution: None,
};
// Chosen by IDENTITY: the one agent saved is the one in use.
let chosen = AcpConfig { agent_id: "test".into(), ..Default::default() };
assert!(entry.is_active(&chosen));
let other = AcpConfig { agent_id: "claude-acp".into(), ..Default::default() };
assert!(!entry.is_active(&other));

// Only a config that names NO agent falls back to the command it runs.
// A config built from `Default` always names one, so it never gets here.
let nameless = AcpConfig {
    agent_id: String::new(),
    endpoint: "test-cmd".into(),
    ..Default::default()
};
assert!(entry.is_active(&nameless));
```
