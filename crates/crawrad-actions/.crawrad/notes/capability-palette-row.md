---
id: capability-palette-row
kind: doc
target_file: src/capability.rs
line_hint: 934
author: 
created: 
title: "palette_row"
tags: []
signature: "pub fn palette_row (item : & PaletteItem) -> String"
---

The text of one command row in the palette: menu path, then the shortcut.

An action of the catalogue shows its menu path; anything else shows its group
and label. The shortcut, when there is one, follows in parentheses.

# Examples

```rust
use crawrad_actions::capability::{PaletteItem, palette_row};

let item = PaletteItem {
    id: "ext.hello".into(),
    label: "Say hello".into(),
    description: String::new(),
    group: "Hello".into(),
    shortcut: Some("Ctrl+H".into()),
};
assert_eq!(palette_row(&item), "Hello: Say hello  (Ctrl+H)");
```
