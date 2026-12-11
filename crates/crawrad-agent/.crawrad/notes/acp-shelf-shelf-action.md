---
id: acp-shelf-shelf-action
kind: doc
target_file: src/acp_shelf.rs
line_hint: 77
author: 
created: 
title: "shelf_action"
tags: []
signature: "pub fn shelf_action (agent : & AcpAgentEntry , cfg : & AcpConfig) -> ShelfAction"
---

Gives what the shelf button offers for this agent.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
assert_eq!(shelf_action(&agents[0], &cfg), ShelfAction::Install);
```
