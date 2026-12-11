---
id: acp-registry-acpagententry-version-label
kind: doc
target_file: src/acp_registry.rs
line_hint: 300
author: 
created: 
title: "version_label"
tags: []
signature: "pub fn version_label (& self) -> String"
---

Gives the version as a label, or nothing when the registry did not say.

# Examples

```rust
use crawrad_agent::acp_registry::parse_registry_json;

let agents = parse_registry_json(r#"{"agents":[
    {"id":"a","name":"A","version":"1.3.0","description":"","authors":[],"license":"MIT"},
    {"id":"b","name":"B","description":"","authors":[],"license":"MIT"}]}"#).unwrap();
assert_eq!(agents[0].version_label(), "(v1.3.0)");
assert_eq!(agents[1].version_label(), "", "unknown says nothing, not something false");
```
