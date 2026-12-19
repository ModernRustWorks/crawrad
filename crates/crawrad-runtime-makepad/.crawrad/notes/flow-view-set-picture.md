---
id: flow-view-set-picture
kind: doc
target_file: src/flow_view.rs
line_hint: 180
author: 
created: 
title: "CrawradFlowView::set_picture"
tags: []
signature: "pub fn set_picture(&mut self, cx: &mut Cx, picture: FlowPicture)"
---

Replaces the displayed `FlowPicture` and schedules a redraw.

# Examples

```rust,no_run
use makepad_widgets::Cx;
use crawrad_flow_view::FlowPicture;
use crawrad_runtime_makepad::CrawradFlowView;

fn update(view: &mut CrawradFlowView, cx: &mut Cx, pic: FlowPicture) {
    view.set_picture(cx, pic);
}
```
