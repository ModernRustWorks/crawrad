---
id: field-view-set-picture
kind: doc
target_file: src/field_view.rs
line_hint: 171
author: 
created: 
title: "CrawradFieldView::set_picture"
tags: []
signature: "pub fn set_picture(&mut self, cx: &mut Cx, picture: FieldPicture)"
---

Shows `picture`; another scene than the one before is shown whole.

# Examples

```rust,no_run
use makepad_widgets::Cx;
use crawrad_flow_view::FieldPicture;
use crawrad_runtime_makepad::CrawradFieldView;

fn open(view: &mut CrawradFieldView, cx: &mut Cx, scene: FieldPicture) {
    view.set_picture(cx, scene);
}
```
