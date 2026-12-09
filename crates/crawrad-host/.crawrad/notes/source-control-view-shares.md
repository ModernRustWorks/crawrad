---
id: source-control-view-shares
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::view_shares"
tags: []
signature: "pub fn view_shares (& self) -> Vec < (String , String) >"
---

The menu's rows, ready to paint.

Each one is the label and why it cannot run -- empty when it can.

Always three rows, in `ShareWay::ALL` order. A row that cannot run is still
drawn, with its sentence: an item that disappears teaches the person that the
panel is missing features, while a greyed item with a reason teaches them
about their repository.

`Push` reads **Publish Branch** while the remote has never seen this branch.
A row whose word does not match what happens is how a person learns not to
trust a panel.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

// Three rows always, each with the sentence that refuses it when it cannot
// run: a panel pointed at no repository draws all three, all refused.
let panel = SourceControl::default();
let rows = panel.view_shares();
assert_eq!(rows.len(), 3);
assert!(rows.iter().all(|(_, why)| !why.is_empty()));
```
