---
id: acp-acpconfig-type-endpoint
kind: doc
target_file: src/acp.rs
line_hint: 240
author: 
created: 
title: "type_endpoint"
tags: []
signature: "pub fn type_endpoint (& mut self , endpoint : & str)"
---

Records a launch command the user typed, which stops naming a chosen agent.

# Examples

```rust
use crawrad_agent::AcpConfig;

let mut cfg = AcpConfig { agent_id: "claude-acp".into(), endpoint: "npx".into(),
    ..Default::default() };
// Saving without touching the box keeps the chosen agent.
cfg.type_endpoint("npx");
assert_eq!(cfg.agent_id, "claude-acp");
// Typing a different command does not: it is no longer that agent.
cfg.type_endpoint("my-own-agent");
assert_eq!(cfg.agent_id, "custom");
```
