---
id: acp-shelf-seed-once
kind: doc
target_file: src/acp_shelf.rs
line_hint: 152
author: 
created: 
title: "seed_once"
tags: []
signature: "pub fn seed_once (agents : & [AcpAgentEntry] , cfg : & mut AcpConfig) -> bool"
---

Fills an empty shelf once, so an update never loses the agent in use.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: "claude-acp".into(), installed: Vec::new(), ..Default::default() };
assert!(seed_once(&agents, &mut cfg));
assert!(cfg.installed.iter().any(|id| id == "claude-acp"));
assert!(!seed_once(&agents, &mut cfg), "once, and only once");
```
