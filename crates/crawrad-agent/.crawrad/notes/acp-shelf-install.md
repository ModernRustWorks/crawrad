---
id: acp-shelf-install
kind: doc
target_file: src/acp_shelf.rs
line_hint: 95
author: 
created: 
title: "install"
tags: []
signature: "pub fn install (agent : & AcpAgentEntry , cfg : & mut AcpConfig)"
---

Puts an agent on the shelf, without choosing it.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
choose("claude-acp", &agents, &mut cfg);
install(&agents[1], &mut cfg);
assert_eq!(cfg.agent_id, "claude-acp", "installing never steals the seat");
```
