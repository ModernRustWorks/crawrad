---
id: hint-place-named-at
kind: doc
target_file: src/hint_place.rs
line_hint: 1
author: 
created: 
title: "named_at"
tags: []
signature: "pub fn named_at(cx: &Cx, place: &WidgetRef, names: &[(&'static str, &'static str)], at: DVec2) -> Option<&'static str>"
---

What the icon under the mouse is called, out of a table of widgets and words.

# Examples

```rust,no_run
use crawrad_runtime_makepad::hint_place::named_at;

let _function = named_at;
```
