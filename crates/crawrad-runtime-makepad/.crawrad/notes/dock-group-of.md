---
id: dock-group-of
kind: doc
target_file: src/dock.rs
line_hint: 105
author: 
created: 
title: "group_of"
tags: []
signature: "pub fn group_of (arrangement : & HashMap < LiveId , DockItem > , tab : LiveId) -> Option < (Vec < LiveId > , usize) >"
---

The tabs of the group that holds `tab`, and which of them is selected.

It is what the area under the editor draws as its strip of tabs: the
dock's own tab bar is hidden in this IDE, so the area asks the
arrangement which resources it holds. `None` when `tab` is in no group --
declared but placed nowhere, or not there at all. A `selected` past the
end, which a saved layout can carry, is read as the last tab.

# Examples

```
use std::collections::HashMap;
use makepad_widgets::*;
use crawrad_runtime_makepad::dock::group_of;
let (term, problems) = (live_id!(tab_terminal), live_id!(tab_problems));
let arr = HashMap::from([(
    live_id!(bottom),
    DockItem::Tabs { tabs: vec![term, problems], selected: 1, closable: true },
)]);
assert_eq!(group_of(&arr, term), Some((vec![term, problems], 1)));
assert_eq!(group_of(&arr, live_id!(tab_design)), None);
```
