---
id: props-props-makepad-text-label
kind: doc
target_file: src/props.rs
line_hint: 2194
author: 
created: 
title: "Props::makepad_text_label"
tags: []
signature: "pub fn makepad_text_label (default : & str) -> PropDesc"
---

The field's own floating label, on the Makepad target (`TextLabel`, #33).

It floats above the frame once the field has content or focus. The key carries
`makepad.` because ADR 0002 keeps a property out of the common core until every
target honours it, and egui and slint are frozen by the owner's rule.

Blank by default, and that is the contract: blank, the control draws exactly as
it did before this property existed. It is not `text_hint` — a hint disappears
on the first keystroke, a label survives it by moving.

# Examples

```rust
use crawrad_registry::Props;

let p = Props::makepad_text_label("Nome fantasia");
assert_eq!(p.key, "makepad.TextLabel");
```
