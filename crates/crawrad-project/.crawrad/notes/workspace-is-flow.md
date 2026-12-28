---
id: workspace-is-flow
kind: doc
target_file: src/workspace.rs
line_hint: 1
author: 
created: 
title: "is_flow"
tags: []
signature: "pub fn is_flow (path : & Path) -> bool"
---

Whether `path` is a game's flow (`.crawflow`, in any letter case).

# Examples

```rust
use crawrad_project::workspace::is_flow;
use std::path::Path;

assert!(is_flow(Path::new("game/pong.crawflow")));
assert!(is_flow(Path::new("PONG.CRAWFLOW")));
assert!(!is_flow(Path::new("src/main.rs")));
```
