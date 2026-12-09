---
id: source-control-close-shares
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::close_shares"
tags: []
signature: "pub fn close_shares (& mut self)"
---

Shuts the menu of ways to reach the remote.

Nothing is typed into this menu, so there is nothing to forget -- unlike the
menu of branches, which carries a half-typed name.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
panel.open_shares();
panel.close_shares();
assert!(!panel.shares_open);
```
