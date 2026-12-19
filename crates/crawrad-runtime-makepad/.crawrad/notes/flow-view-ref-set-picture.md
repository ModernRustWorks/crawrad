---
id: flow-view-ref-set-picture
kind: doc
target_file: src/flow_view.rs
line_hint: 392
author: 
created: 
title: "CrawradFlowViewRef::set_picture"
tags: []
signature: "pub fn set_picture(&self, cx: &mut Cx, picture: FlowPicture)"
---

Replaces the displayed `FlowPicture` on a widget ref and redraws.

# Examples

```rust,no_run
use makepad_widgets::Cx;
use crawrad_flow_view::FlowPicture;
use crawrad_runtime_makepad::CrawradFlowViewRef;

fn update(view: &CrawradFlowViewRef, cx: &mut Cx, pic: FlowPicture) {
    view.set_picture(cx, pic);
}
```
