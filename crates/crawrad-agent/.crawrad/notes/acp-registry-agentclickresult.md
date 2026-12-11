---
id: acp-registry-agentclickresult
kind: doc
target_file: src/acp_registry.rs
line_hint: 964
author: 
created: 
title: "AgentClickResult"
tags: []
signature: "pub enum AgentClickResult"
---

Result of clicking an agent action in the options catalog.

# Examples

```rust
use crawrad_agent::acp_registry::AgentClickResult;

// Every outcome is about the SHELF: having the agent, or not. Which one is
// working now is the chat's question, and never this button's.
let res = AgentClickResult::Removed("Claude Agent".to_string());
assert!(matches!(res, AgentClickResult::Removed(name) if name == "Claude Agent"));
```
