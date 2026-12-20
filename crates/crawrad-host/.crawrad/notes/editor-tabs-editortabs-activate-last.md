---
id: editor-tabs-editortabs-activate-last
kind: doc
target_file: src/editor_tabs.rs
line_hint: 127
author: 
created: 
title: "EditorTabs::activate_last"
tags: []
signature: "pub fn activate_last (& mut self) -> bool"
---

Brings the last active code tab back to the front, if any file is open.

When the last open form is closed while code files remain open, the
editor returns to the last active code file instead of stranding open
buffers behind an empty design canvas.

# Examples

```rust
use crawrad_host::editor_tabs::EditorTabs;

let mut tabs = EditorTabs::default();
tabs.open("src/main.rs");
tabs.show_design();
assert!(tabs.activate_last());
assert_eq!(tabs.active_index(), Some(0));
```
