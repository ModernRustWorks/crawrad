---
id: field-label-label-for
kind: doc
target_file: src/targets/makepad/components/field_label.rs
line_hint: 40
author: 
created: 
title: "label_for"
tags: []
signature: "pub (crate) fn label_for (doc : & Document , node : & Node , name : & str , x : f32 , y : f32 , content_is_empty : bool) -> String"
---

The field's floating label, decided and emitted in one call.

Every boxed field asks the same three questions before emitting: what the
label says, whether it floats for a form at rest, and at what size. They were
written out at each call site, and the fifth copy -- the Memo's (#196) --
is what pushed the duplication gate over its line. One place now, which is
also where the rule belongs.

`content_is_empty` is about the field's OWN text. The label floats over
content and sits inside the box while there is none: the half of Flutter's
`floatingLabelBehavior: auto` that a form at rest can answer, since nothing
has focus until somebody touches it.

A field with no `TextLabel` gets an empty string back, which is the contract
of the blank default: it emits byte for byte what it emitted before any of
this existed.

# Examples

```rust
// Proved through the emitted text in
// `src/test/targets/makepad/test.rs`, for the Edit and for the Memo.
```
