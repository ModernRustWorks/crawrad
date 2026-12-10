---
id: acp-shelf-choose
kind: doc
target_file: src/acp_shelf.rs
line_hint: 135
author: 
created: 
title: "choose"
tags: []
signature: "pub fn choose (id : & str , agents : & [AcpAgentEntry] , cfg : & mut AcpConfig) -> bool"
---

Makes one agent the one that works now, if it is on the shelf.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
assert!(!choose("claude-acp", &agents, &mut cfg), "not installed");
install(&agents[0], &mut cfg);
assert!(choose("claude-acp", &agents, &mut cfg));
```
