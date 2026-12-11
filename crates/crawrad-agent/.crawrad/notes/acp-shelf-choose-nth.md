---
id: acp-shelf-choose-nth
kind: doc
target_file: src/acp_shelf.rs
line_hint: 172
author: 
created: 
title: "choose_nth"
tags: []
signature: "pub fn choose_nth (nth : usize , agents : & [AcpAgentEntry] , cfg : & mut AcpConfig) -> bool"
---

Chooses the agent at this place in the offered list, by what was clicked.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
assert!(choose_nth(0, &agents, &mut cfg));
assert_eq!(cfg.agent_id, "a");
assert!(!choose_nth(9, &agents, &mut cfg), "a row nobody saw is not a choice");
```
