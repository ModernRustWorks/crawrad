---
id: source-control-open-shares
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::open_shares"
tags: []
signature: "pub fn open_shares (& mut self)"
---

Opens the menu of ways to reach the remote.

It reads nothing from git. Every row's state comes from the status the panel
already holds -- the branch, its upstream, whether anything is committed at
all -- so opening the menu costs nothing and cannot fail.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
panel.open_shares();
assert!(panel.shares_open);
```
