---
id: acp-shelf-uninstall
kind: doc
target_file: src/acp_shelf.rs
line_hint: 107
author: 
created: 
title: "uninstall"
tags: []
signature: "pub fn uninstall (agent : & AcpAgentEntry , cfg : & mut AcpConfig)"
---

Takes an agent off the shelf, emptying the seat when it was the one in use.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
choose("claude-acp", &agents, &mut cfg);
uninstall(&agents[0], &mut cfg);
assert!(cfg.agent_id.is_empty(), "the seat is empty, and says so");
```
