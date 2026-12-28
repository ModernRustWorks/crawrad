---
id: web-run-webrun-card
kind: doc
target_file: src/web_run.rs
line_hint: 476
author: 
created: 
title: "card"
tags: []
signature: "pub fn card (& mut self) -> Option < crate :: build_progress :: BuildProgress >"
---

The Run card of the browser Run as it stands, for the window to draw.

# Examples

```rust
use crawrad_project::web_run::WebRun;

assert!(WebRun::default().card().is_none());
```
