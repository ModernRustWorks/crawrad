---
id: picks-clicked-row
kind: doc
target_file: src/picks.rs
line_hint: 9
author: 
created: 
title: "clicked_row"
tags: []
signature: "pub fn clicked_row (list : & PortalListRef , actions : & Actions) -> Option < usize >"
---

The row of `list` whose `alvo` button `actions` clicked, if any.

Every list row of the IDE that answers a click names its button `alvo`;
this is the one place that asks the list which row it was.

# Examples

```
use makepad_widgets::*;
use crawrad_runtime_makepad::picks::clicked_row;
// a list nobody drew has no row to have been clicked
assert_eq!(clicked_row(&PortalListRef::default(), &[]), None);
```
