---
id: dock-settled
kind: doc
target_file: src/dock.rs
line_hint: 486
author: 
created: 
title: "settled"
tags: []
signature: "pub fn settled(before: &HashMap<LiveId, DockItem>, mut after: HashMap<LiveId, DockItem>, tab: LiveId, width: f64) -> Option<HashMap<LiveId, DockItem>>"
---

The arrangement after a panel was moved or taken away, with its room right.

The dock splits a column in two when a panel is docked in it, and squeezes
what was there. Here the outer column grows by the `width` of the panel, and
gives it back when the panel leaves. `before` is how it was before the move.
`None` when every column is already as it should be.

# Examples

```rust
use std::collections::HashMap;
use crawrad_runtime_makepad::dock::{lone_group, settled};
use makepad_widgets::*;

let page = live_id!(page);
let all = HashMap::from([(live_id!(root), lone_group(page))]);
assert!(settled(&all, all.clone(), page, 300.0).is_none());
```
