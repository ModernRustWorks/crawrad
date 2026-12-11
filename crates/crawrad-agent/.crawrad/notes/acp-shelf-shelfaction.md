---
id: acp-shelf-shelfaction
kind: doc
target_file: src/acp_shelf.rs
line_hint: 25
author: 
created: 
title: "ShelfAction"
tags: []
signature: "pub enum ShelfAction"
---

Says what the shelf button does: install, uninstall, or a missing need.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::parse_registry_json, acp_shelf::*};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"claude-acp","name":"Claude Agent","description":"","authors":[],"license":"MIT"},
    {"id":"auggie","name":"Auggie CLI","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
let mut cfg = AcpConfig { agent_id: String::new(), installed: Vec::new(), ..Default::default() };
assert_eq!(shelf_action(&agents[0], &cfg), ShelfAction::Install);
install(&agents[0], &mut cfg);
assert_eq!(shelf_action(&agents[0], &cfg), ShelfAction::Uninstall);
```
