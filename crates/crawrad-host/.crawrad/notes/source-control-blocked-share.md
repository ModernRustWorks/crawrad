---
id: source-control-blocked-share
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::blocked_share"
tags: []
signature: "pub fn blocked_share (& self , way : ShareWay) -> Option < String >"
---

Why a way cannot run now, in a sentence, or nothing when it can.

A greyed row nobody can explain is a defect: this is the same rule the Commit
button follows, and the sentence travels with the row rather than living in
the view.

Four refusals, in the order they are asked:

- no repository at all;
- nothing committed yet -- an unborn branch has nothing to send and nothing
  to follow;
- a detached head, which is not a branch and cannot track one;
- for `Pull` and `Sync`, a branch the remote has never seen. There is no
  upstream to bring anything in FROM. `Push` stays live in that state on
  purpose: it is the way out of it.

# Examples

```rust
use crawrad_host::source_control::{ShareWay, SourceControl};

// A panel pointed at no repository refuses every way.
let panel = SourceControl::default();
assert!(panel.blocked_share(ShareWay::Pull).is_some());
assert!(panel.blocked_share(ShareWay::Push).is_some());
```
