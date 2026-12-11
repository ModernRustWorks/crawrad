---
id: dock-born-under
kind: doc
target_file: src/dock.rs
line_hint: 120
author: 
created: 
title: "born_under"
tags: []
signature: "pub fn born_under (mut arrangement : HashMap < LiveId , DockItem > , mine : LiveId , anchor : LiveId , height : f64 ,) -> Option < HashMap < LiveId , DockItem > >"
---

Opens a strip for `mine` under the group that holds `anchor`.

**The arrangement with `mine` in a new strip under the group that holds
`anchor`**: that group is split, `anchor`'s group on top, `mine` below,
`height` tall.

# Examples

```
use std::collections::HashMap;
use makepad_widgets::*;
use makepad_widgets::splitter::SplitterAlign;
use crawrad_runtime_makepad::dock::{born_under, side_by_side};
let (editor, term) = (live_id!(tab_editor), live_id!(tab_term));
let arr = HashMap::from([
    (live_id!(root), side_by_side(live_id!(left), live_id!(center), SplitterAlign::FromA(300.0))),
    (live_id!(left), DockItem::Tabs { tabs: vec![], selected: 0, closable: true }),
    (live_id!(center), DockItem::Tabs { tabs: vec![editor], selected: 0, closable: true }),
]);
let born = born_under(arr, term, editor, 200.0).unwrap();
// the editor's group still holds only the editor
assert!(matches!(&born[&live_id!(center)], DockItem::Tabs { tabs, .. } if tabs == &vec![editor]));
```
