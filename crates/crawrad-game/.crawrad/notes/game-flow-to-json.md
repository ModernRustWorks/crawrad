---
id: game-flow-to-json
kind: doc
target_file: src/flow.rs
line_hint: 36
author: 
created: 
title: "Flow::to_json"
tags: []
signature: "pub fn to_json(&self) -> Result<String, serde_json::Error>"
---

Serializes this `Flow` to pretty-printed JSON.

# Examples

```rust
use crawrad_game::Flow;

let flow = Flow {
    version: 1,
    start: "Title".to_string(),
    scenes: Vec::new(),
    transitions: Vec::new(),
};
assert!(flow.to_json().unwrap().contains("\"Title\""));
```

# Errors

Returns the `serde_json` error if serialisation fails.
