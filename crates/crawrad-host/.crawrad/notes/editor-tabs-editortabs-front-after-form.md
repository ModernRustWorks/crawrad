---
id: editor-tabs-editortabs-front-after-form
kind: doc
target_file: src/editor_tabs.rs
line_hint: 170
author: 
created: 
title: "EditorTabs::front_after_form"
tags: []
signature: "pub fn front_after_form (& mut self , form_open : bool) -> bool"
---

The tab in front after the form in front changed; `true` for a code tab.

While a form is open its Design tab comes to the front, as before. When
the last form closed and code files are still open, the last code tab
comes back: the IDE used to show an empty designer, and F12 could not
reach the open files, so their unsaved edits were hidden (#365).

# Examples

```rust
use crawrad_host::editor_tabs::EditorTabs;

let mut tabs = EditorTabs::default();
tabs.open("README.md");
assert!(!tabs.front_after_form(true));
assert!(tabs.front_after_form(false));
assert_eq!(tabs.active_index(), Some(0));
```
