---
id: targets-makepad-form-form-background
kind: doc
target_file: src/targets/makepad/form.rs
line_hint: 898
author: 
created: 
title: "form_background"
tags: []
signature: "pub fn form_background (root : & Node) -> String"
---

The colour the form paints behind everything.

Its own `Color` when it has one, white when the form is declared light, the
theme's otherwise. A function because two callers need the same answer: the
form, and the floating label of #33, whose patch of background cuts the field's
top border and so has to match what is behind the field.

# Examples

```ignore
let bg = form_background(root);
```
