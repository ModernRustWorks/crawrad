---
id: pull-state-pulled
kind: doc
target_file: src/pull.rs
line_hint: 45
author: 
created: 
title: "State::pulled"
tags: []
signature: "pub fn pulled (& mut self , key : & str , asked : u64 , items : Vec < Value >) -> bool"
---

Records the answer to question `asked`, unless a newer one is kept.

A `full` answer; `false` when one asked later is already kept (answers can
cross on the wire).

# Examples

```rust
use crawrad_lsp::pull::State;

let mut state = State::default();
assert!(state.pulled("lib.rs", 1, Vec::new()));
```
