---
id: game-flow-from-json
kind: doc
target_file: src/flow.rs
line_hint: 30
author: 
created: 
title: "Flow::from_json"
tags: []
signature: "pub fn from_json(json: &str) -> Result<Self, serde_json::Error>"
---

Deserializes a `Flow` from a JSON string.

# Examples

```rust
use crawrad_game::Flow;

let flow = Flow::from_json(r#"{"version":1,"start":"Title","scenes":[]}"#).unwrap();
assert_eq!(flow.start, "Title");
```

# Errors

Returns the `serde_json` error when the text is not a valid `.crawflow`.
