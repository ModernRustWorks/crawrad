---
id: field-label-inside-text
kind: doc
target_file: src/targets/makepad/components/field_label.rs
line_hint: 88
author: 
created: 
title: "inside_text"
tags: []
signature: "pub (crate) fn inside_text (node : & Node , hint_esc : & str , floats : bool) -> String"
---

What a field shows inside while its label has not floated (#184).

Unfloated, the label IS the placeholder, which is what makes a labelled
field readable before the first click. The hint only gets the inside once
the label has left it.
