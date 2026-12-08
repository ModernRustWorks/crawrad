---
id: source-control-commitway
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "CommitWay"
tags: []
signature: "pub enum CommitWay"
---

The ways of committing the panel offers, in the order it lists them.

The shape comes from the reference the owner gave (08/12/2026): one
button with a menu beside it.

Two of them work. The other two are named here on purpose rather than
hidden, because what is taken off the screen is what gets forgotten --
they are the next brick of #153 and they say so when pressed.

# Examples

```rust
// Listed by `CommitWay::ALL`, performed by `SourceControl::commit_by`.
```
