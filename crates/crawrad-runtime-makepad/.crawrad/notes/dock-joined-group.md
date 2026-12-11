---
id: dock-joined-group
kind: doc
target_file: src/dock.rs
line_hint: 120
author: 
created: 
title: "joined_group"
tags: []
signature: "pub fn joined_group (mut arrangement : HashMap < LiveId , DockItem > , mine : LiveId , siblings : & [LiveId] ,) -> Option < HashMap < LiveId , DockItem > >"
---

Puts `mine` as a tab in the group that holds one of `siblings`.

**The arrangement with `mine` as a tab of the group that already holds
one of `siblings`**, or `None` when none of them has a group yet.

Done on the arrangement, not by dropping on a rect: a tab born in the
same frame as its sibling measures zero there.

# Examples

```
use std::collections::HashMap;
use makepad_widgets::*;
use crawrad_runtime_makepad::dock::joined_group;
let (a, b) = (live_id!(tab_a), live_id!(tab_b));
let arr = HashMap::from([(
    live_id!(bottom),
    DockItem::Tabs { tabs: vec![a], selected: 0, closable: true },
)]);
let joined = joined_group(arr, b, &[a]).unwrap();
assert!(matches!(&joined[&live_id!(bottom)], DockItem::Tabs { tabs, .. } if tabs == &vec![a, b]));
```
