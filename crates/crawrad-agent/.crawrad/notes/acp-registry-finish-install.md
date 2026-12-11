---
id: acp-registry-finish-install
kind: doc
target_file: src/acp_registry.rs
line_hint: 1097
author: 
created: 
title: "finish_install"
tags: []
signature: "pub fn finish_install (res : InstallEnding , cfg : & mut crate :: AcpConfig) -> String"
---

Finishes a download, putting the agent on the shelf when it landed.

# Examples

```rust
use crawrad_agent::{AcpConfig, acp_registry::finish_install};

let mut cfg = AcpConfig { installed: Vec::new(), ..Default::default() };
let said = finish_install(Err("no network".to_string()), &mut cfg);
assert_eq!(said, "no network");
assert!(cfg.installed.is_empty(), "a failed download offers nothing");
```
