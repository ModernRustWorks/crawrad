---
id: card-crawformcardref-set-border
kind: doc
target_file: src/card.rs
line_hint: 1
author: 
created: 
title: "CrawradFormCardRef::set_border"
tags: []
signature: "pub fn set_border (& self , cx : & mut Cx , width : i64 , color : [f32 ; 4])"
---

The outline of the card; alpha 0 keeps the colour it has.

# Examples

```rust,no_run
// Makepad Cx and WidgetRef require the Makepad application runtime.
use crawrad_runtime_makepad::card::CrawradFormCardRef;
use makepad_widgets::Cx;

fn no_outline(cx: &mut Cx, card: &CrawradFormCardRef) {
    card.set_border(cx, 0, [0.0; 4]);
}
```
