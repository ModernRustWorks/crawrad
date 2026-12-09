---
id: source-control-shareway-label
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "ShareWay::label"
tags: []
signature: "pub fn label (self) -> & 'static str"
---

What the menu row says, for a branch the remote already has.

The word for `Push` is not always this one. While the remote has never seen
the branch, the row reads **Publish Branch**, because that is what pressing
it does -- it sends the branch AND sets it to follow the copy it creates.
That wording is decided by `SourceControl::view_shares`, which is the only
place that knows whether there is an upstream.

# Examples

```rust
use crawrad_host::source_control::ShareWay;

assert_eq!(ShareWay::Pull.label(), "Pull");
assert_eq!(ShareWay::Sync.label(), "Sync");
```
