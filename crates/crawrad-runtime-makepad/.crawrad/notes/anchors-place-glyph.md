---
id: anchors-place-glyph
kind: doc
target_file: src/anchors.rs
line_hint: 87
author: 
created: 
title: "place_glyph"
tags: []
signature: "pub fn place_glyph (cx : & mut Cx , glyph : & WidgetRef , button : (f64 , f64 , f64 , f64) , a : Anchors , grown : DVec2 , centred : bool ,)"
---

Moves a button's glyph view to stay on the button's anchored rect.

# Examples

```rust,ignore
use makepad_widgets::*;
use crawrad_runtime_makepad::anchors::{place_glyph, Anchors};

fn example(cx: &mut Cx, glyph: &WidgetRef) {
    place_glyph(cx, glyph, (10.0, 10.0, 32.0, 32.0), Anchors::default(), dvec2(0.0, 0.0), true);
}
```
