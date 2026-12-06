---
id: targets-makepad-form-background-behind
kind: doc
target_file: src/targets/makepad/form.rs
line_hint: 926
author: 
created: 
title: "background_behind"
tags: []
signature: "pub fn background_behind (doc : & Document , node_id : & str) -> String"
---

What is painted behind this control (#33).

The nearest container that paints its own background wins; if none does, the
form's colour does. The rule is the house's own
`parenting::paints_own_background`: with `ParentColor` on a control paints
nothing and what is behind shows through, at any depth.

# Examples

```ignore
let behind = background_behind(doc, &node.id);
```
