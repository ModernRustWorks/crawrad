---
id: dock-toggled-max
kind: doc
target_file: src/dock.rs
line_hint: 140
author: 
created: 
title: "toggled_max"
tags: []
signature: "pub fn toggled_max (mut arrangement : HashMap < LiveId , DockItem > , tab : LiveId , was : Option < SplitterAlign > ,) -> Option < (HashMap < LiveId , DockItem > , Option < SplitterAlign >) >"
---

Maximizes the area that holds `tab`, or restores it from `was`.

The owner, with VS Code's panel as the reference: the maximize button makes
the area under the editor take the whole editor column. The splitter whose
lower side is that area goes to the top; the place it had comes back so the
same button restores it. With `was` given, the area is restored to it and
nothing is kept; without, it is maximized and the old place is answered.
`None` when `tab` is in no group, or its group is under no splitter.

# Examples

```
use std::collections::HashMap;
use makepad_widgets::*;
use makepad_widgets::splitter::{SplitterAlign, SplitterAxis};
use crawrad_runtime_makepad::dock::toggled_max;
let term = live_id!(tab_terminal);
let arr = HashMap::from([
    (live_id!(split), DockItem::Splitter { axis: SplitterAxis::Vertical, align: SplitterAlign::FromB(200.0), a: live_id!(editor), b: live_id!(bottom) }),
    (live_id!(bottom), DockItem::Tabs { tabs: vec![term], selected: 0, closable: true }),
]);
let (big, was) = toggled_max(arr, term, None).unwrap();
assert!(matches!(was, Some(SplitterAlign::FromB(h)) if h == 200.0));
let (back, kept) = toggled_max(big, term, was).unwrap();
assert!(kept.is_none());
assert!(matches!(back[&live_id!(split)], DockItem::Splitter { align: SplitterAlign::FromB(h), .. } if h == 200.0));
```
