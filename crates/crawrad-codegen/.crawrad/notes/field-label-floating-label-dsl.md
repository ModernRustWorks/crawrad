---
id: field-label-floating-label-dsl
kind: doc
target_file: src/targets/makepad/components/field_label.rs
line_hint: 30
author: 
created: 
title: "floating_label_dsl"
tags: []
signature: "pub (crate) fn floating_label_dsl (doc : & Document , node : & Node , name : & str , x : f32 , y : f32 , points : f32 , floats : bool) -> String"
---

The DSL of a field's floating label (#184), or nothing at all.

The label hangs on the field's FRAME, as it does in Flutter, so every boxed
field emits it through this one function instead of carrying a copy that
drifts. The geometry comes from `crawrad_component::text_line::floating_label`,
the same sum the designer canvas reads.

A field with no label emits byte for byte what it emitted before this
existed.
