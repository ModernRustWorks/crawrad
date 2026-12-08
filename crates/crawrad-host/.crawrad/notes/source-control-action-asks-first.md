---
id: source-control-action-asks-first
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "Action::asks_first"
tags: []
signature: "pub fn asks_first (self) -> bool"
---

Whether the panel must ask before doing this.

Discard is the only one that destroys work, and it destroys work that
git has no copy of. The question belongs to the panel; this is here so
the panel cannot forget which action needs it.

# Examples

```rust
use crawrad_host::source_control::Action;
assert!(Action::Discard.asks_first());
assert!(!Action::Stage.asks_first());
```
