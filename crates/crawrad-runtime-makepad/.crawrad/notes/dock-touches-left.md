---
id: dock-touches-left
kind: doc
target_file: src/dock.rs
line_hint: 154
author: 
created: 
title: "touches_left"
tags: []
signature: "pub fn touches_left(arrangement: &HashMap<LiveId, DockItem>, tab: LiveId) -> bool"
---

Whether the group of `tab` touches the left side of the dock.

Every splitter above it that has two sides has it on the left one.

# Examples

```rust
use std::collections::HashMap;
use crawrad_runtime_makepad::dock::{lone_group, side_by_side, touches_left};
use makepad_widgets::splitter::SplitterAlign;
use makepad_widgets::*;

let (tools, page) = (live_id!(tools), live_id!(page));
let all = HashMap::from([
    (live_id!(root), side_by_side(live_id!(a), live_id!(b), SplitterAlign::Weighted(0.5))),
    (live_id!(a), lone_group(tools)),
    (live_id!(b), lone_group(page)),
]);
assert!(touches_left(&all, tools));
assert!(!touches_left(&all, page));
```
