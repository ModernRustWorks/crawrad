---
id: source-control-start-branch
kind: doc
target_file: src/source_control.rs
line_hint: 560
author: 
created: 
title: "SourceControl::start_branch"
tags: []
signature: "pub fn start_branch (& mut self) -> Result < String , String >"
---

Starts the branch the person named, and moves to it.

# Errors

Said out loud when the name is blank — a button that does nothing because a
box is empty teaches nothing — and with git's own words when git refused the
name.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
assert_eq!(panel.start_branch(), Err("a branch needs a name".to_string()));
```
