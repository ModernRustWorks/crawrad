---
id: source-control-close-branches
kind: doc
target_file: src/source_control.rs
line_hint: 560
author: 
created: 
title: "SourceControl::close_branches"
tags: []
signature: "pub fn close_branches (& mut self)"
---

Shuts the menu of branches, and forgets what the person was typing.

The half-typed name goes with it on purpose: a name left in the box reappears
the next time the menu opens, over a repository that may be on another branch
entirely.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
panel.new_branch = "feat/a".to_string();
panel.close_branches();
assert!(panel.new_branch.is_empty());
assert!(!panel.branches_open);
```
