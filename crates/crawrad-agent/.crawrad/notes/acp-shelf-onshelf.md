---
id: acp-shelf-onshelf
kind: doc
target_file: src/acp_shelf.rs
line_hint: 67
author: 
created: 
title: "OnShelf"
tags: []
signature: "pub struct OnShelf"
---

An agent the chat can offer: on the shelf, and either chosen or not.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
install(&agents[0], &mut cfg);
choose("claude-acp", &agents, &mut cfg);
let shelf = on_shelf(&agents, &cfg);
assert_eq!(shelf[0].name, "Claude Agent");
assert!(shelf[0].chosen);
```
