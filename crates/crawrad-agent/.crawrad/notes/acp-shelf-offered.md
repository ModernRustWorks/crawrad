---
id: acp-shelf-offered
kind: doc
target_file: src/acp_shelf.rs
line_hint: 160
author: 
created: 
title: "offered"
tags: []
signature: "pub fn offered (agents : & [AcpAgentEntry] , cfg : & AcpConfig) -> Vec < (String , bool) >"
---

Gives the list a chat widget draws: each name, and whether it is the one.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
choose("a", &agents, &mut cfg);
assert_eq!(offered(&agents, &cfg), vec![("A".to_string(), true)]);
```
