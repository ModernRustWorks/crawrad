---
id: dock-put-back
kind: doc
target_file: src/dock.rs
line_hint: 209
author: 
created: 
title: "put_back"
tags: []
signature: "pub fn put_back(mut all: HashMap<LiveId, DockItem>, panel: (LiveId, LiveId, DockItem), side: Side) -> Option<HashMap<LiveId, DockItem>>"
---

The arrangement with a panel put back in it, shown.

`panel` is the group it has when it is a column, its tab and what the tab
is. `None` when there is nothing to put it beside.

# Examples

```rust
use std::collections::HashMap;
use crawrad_runtime_makepad::dock::{Side, lone_group, put_back, touches_left};
use makepad_widgets::*;

let (tools, page) = (live_id!(tools), live_id!(page));
let all = HashMap::from([(live_id!(root), lone_group(page))]);
let panel = (live_id!(group), tools, lone_group(tools));
let all = put_back(all, panel, Side::Left(300.0)).unwrap();
assert!(touches_left(&all, tools));
```
