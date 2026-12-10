---
id: acp-registry-remove-binary-agent
kind: doc
target_file: src/acp_registry.rs
line_hint: 1115
author: 
created: 
title: "remove_binary_agent"
tags: []
signature: "pub fn remove_binary_agent (agent : & AcpAgentEntry , platform : & str , agents_dir : & std :: path :: Path)"
---

Deletes an agent's downloaded binary, if it had one, quietly.

# Examples

```rust
use crawrad_agent::acp_registry::{parse_registry_json, remove_binary_agent};

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
// Not a binary distribution: nothing on disk to take away, and no complaint.
remove_binary_agent(&agents[0], "windows-x64", std::path::Path::new("."));
```
