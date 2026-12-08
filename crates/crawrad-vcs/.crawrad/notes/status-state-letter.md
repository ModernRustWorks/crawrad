---
id: status-state-letter
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "State::letter"
tags: []
signature: "pub fn letter (self) -> & 'static str"
---

The single letter the panel shows, as git spells it.

# Examples

```rust
use crawrad_vcs::status::State;

assert_eq!(State::Deleted.letter(), "D");
assert_eq!(State::Unchanged.letter(), " ");
```
