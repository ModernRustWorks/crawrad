---
id: source-control-shareway
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "ShareWay"
tags: []
signature: "pub enum ShareWay"
---

The three things the panel can do with the remote.

On its own, with no commit of its own attached.

Until this existed the only way out of the IDE was `Commit & Push`: someone
with nothing to commit could not pull, which is the ordinary first act of a
working day. The reference puts Pull, Push and Sync behind one control in the
panel, and so do we.

`Sync` is pull then push, in that order and never the other way: a push
refused because the upstream moved is the ordinary case, and pressing again
for something the panel could have done is an errand.

# Examples

```rust
use crawrad_host::source_control::ShareWay;

assert_eq!(ShareWay::ALL.len(), 3);
assert_eq!(ShareWay::ALL[0], ShareWay::Pull);
```
