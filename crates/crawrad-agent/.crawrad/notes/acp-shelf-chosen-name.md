---
id: acp-shelf-chosen-name
kind: doc
target_file: src/acp_shelf.rs
line_hint: 160
author: 
created: 
title: "chosen_name"
tags: []
signature: "pub fn chosen_name (agents : & [AcpAgentEntry] , cfg : & AcpConfig) -> String"
---

Gives the name of the agent that works now, or says that none does.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
assert_eq!(chosen_name(&agents, &cfg), "No agent");
install(&agents[0], &mut cfg);
choose("auggie", &agents, &mut cfg);
assert_eq!(chosen_name(&agents, &cfg), "Auggie CLI", "it names the one picked");
```
