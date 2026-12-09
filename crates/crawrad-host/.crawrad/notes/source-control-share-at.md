---
id: source-control-share-at
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::share_at"
tags: []
signature: "pub fn share_at (& mut self , at : usize) -> Result < String , String >"
---

Runs the way the menu drew at that index, and closes the menu.

The index is into the rows the menu DREW, which is `ShareWay::ALL` order; an
index past the end is not an error, because a click can arrive for a row that
is no longer there.

`Push` goes through `send_out`, so it publishes a branch the remote has never
seen instead of failing with git's advice to go and type git elsewhere.

# Errors

With the row's own refusal from `blocked_share` when it is not allowed, and
with git's words -- named by the step that stopped -- when git refused.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

// An index past the last row is not an error.
let mut panel = SourceControl::default();
assert_eq!(panel.share_at(9), Ok(String::new()));
```
