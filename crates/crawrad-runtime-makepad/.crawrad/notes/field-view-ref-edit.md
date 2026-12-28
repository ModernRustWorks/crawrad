---
id: field-view-ref-edit
kind: doc
target_file: src/field_view.rs
line_hint: 441
author: 
created: 
title: "CrawradFieldViewRef::edit"
tags: []
signature: "pub fn edit(&self, actions: &Actions) -> Option<FieldEdit>"
---

What the person asked of the scene.

# Examples

```rust
use makepad_widgets::Actions;
use crawrad_flow_view::FieldEdit;
use crawrad_runtime_makepad::CrawradFieldViewRef;

fn asked(view: &CrawradFieldViewRef, actions: &Actions) -> Option<FieldEdit> {
    view.edit(actions)
}
```
