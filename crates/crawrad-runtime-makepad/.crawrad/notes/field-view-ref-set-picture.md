---
id: field-view-ref-set-picture
kind: doc
target_file: src/field_view.rs
line_hint: 419
author: 
created: 
title: "CrawradFieldViewRef::set_picture"
tags: []
signature: "pub fn set_picture(&self, cx: &mut Cx, picture: FieldPicture)"
---

Shows the open scene.

# Examples

```rust,no_run
use makepad_widgets::Cx;
use crawrad_flow_view::FieldPicture;
use crawrad_runtime_makepad::CrawradFieldViewRef;

fn open(view: &CrawradFieldViewRef, cx: &mut Cx, scene: FieldPicture) {
    view.set_picture(cx, scene);
}
```
