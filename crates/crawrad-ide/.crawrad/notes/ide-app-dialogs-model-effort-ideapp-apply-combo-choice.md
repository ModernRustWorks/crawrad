---
id: ide-app-dialogs-model-effort-ideapp-apply-combo-choice
kind: doc
target_file: src/ide_app/dialogs/model_effort.rs
line_hint: 60
author: 
created: 
title: "IdeApp::apply_combo_choice"
tags: []
signature: "pub (in super :: super) fn apply_combo_choice (& mut self , cx : & mut Cx , list : usize , at : usize)"
---

Carries a choice an agent made into the screen that owns the combo.

A reader's click goes through the combo's own action, which the dialog
polls; `dialog.set_field` does not pass there, so without this the pick
would show in the field and change nothing underneath.

# Examples

```rust,ignore
app.apply_combo_choice(cx, 1, 2);
```
