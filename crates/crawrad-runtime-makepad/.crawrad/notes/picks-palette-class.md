---
id: picks-palette-class
kind: doc
target_file: src/picks.rs
line_hint: 16
author: 
created: 
title: "palette_class"
tags: []
signature: "pub fn palette_class (items : & [DragItem]) -> Option < String >"
---

The class a drag from the component palette carries, if it is one.

The palette marks its drags with the `crawrad_paleta` id, so a file
dragged in from the desktop is never read as a component to drop.

# Examples

```
use makepad_widgets::*;
use crawrad_runtime_makepad::picks::palette_class;
let from_palette = DragItem::FilePath { path: "Button".into(), internal_id: Some(live_id!(crawrad_paleta)) };
let from_desktop = DragItem::FilePath { path: "C:/a.txt".into(), internal_id: None };
assert_eq!(palette_class(&[from_palette]).as_deref(), Some("Button"));
assert_eq!(palette_class(&[from_desktop]), None);
```
