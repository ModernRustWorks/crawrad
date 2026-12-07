---
id: edit-set-floating-label
kind: doc
target_file: src/edit.rs
line_hint: 47
author: 
created: 
title: "set_floating_label"
tags: []
signature: "pub fn set_floating_label (cx : & mut Cx , ui : & WidgetRef , field : & [LiveId] , label : & [LiveId] , label_text : & str , hint : & str , text : & str ,)"
---

Drives the field's own floating label (#33).

Whether it shows, what it says, and what the empty field says.

No geometry: in the owner's option C the label sits ON the field's top border,
so the field's text never moves and everything about position and size is
static in the generated `live_design!`.

Blank `label_text` means the field is exactly what it was before #33 existed.
The box being too short for two lines means the label never floats — it stays
inside as the placeholder, which is Flutter's `floatingLabelBehavior: never`.

# Examples

The one line the generated `sync` writes per field:

```ignore
crawrad_runtime_makepad::edit::set_floating_label(
    cx,
    &self.ui,
    id!(edt_name),
    id!(edt_name_label),
    "Nome fantasia",
    &self.form.edt_name.text_hint,
    &self.form.edt_name.text,
);
```
