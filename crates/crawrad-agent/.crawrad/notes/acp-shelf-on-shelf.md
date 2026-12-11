---
id: acp-shelf-on-shelf
kind: doc
target_file: src/acp_shelf.rs
line_hint: 117
author: 
created: 
title: "on_shelf"
tags: []
signature: "pub fn on_shelf (agents : & [AcpAgentEntry] , cfg : & AcpConfig) -> Vec < OnShelf >"
---

Gives the list the chat shows, in registry order, with exactly one mark.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
install(&agents[1], &mut cfg);
choose("auggie", &agents, &mut cfg);
assert_eq!(on_shelf(&agents, &cfg).iter().filter(|a| a.chosen).count(), 1);
```
