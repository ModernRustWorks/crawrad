---
id: acp-registry-acpagententry-answers-to
kind: doc
target_file: src/acp_registry.rs
line_hint: 280
author: 
created: 
title: "answers_to"
tags: []
signature: "pub fn answers_to (& self , chosen : & str) -> bool"
---

Tells whether this entry is the agent saved under the chosen identity.

# Examples

```rust
use crawrad_agent::acp_registry::parse_registry_json;

let agents = parse_registry_json(r#"{"agents":[{"id":"claude-acp","name":"Claude Agent",
    "description":"","authors":["Anthropic"],"license":"proprietary"}]}"#).unwrap();
let claude = &agents[0];
assert!(claude.answers_to("claude-acp"));
assert!(!claude.answers_to("agoragentic-acp"));
```
