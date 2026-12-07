---
id: components-edit-field-label
kind: doc
target_file: src/components/edit.rs
line_hint: 60
author: 
created: 
title: "field_label"
tags: []
signature: "pub fn field_label (c : & MakepadCtl) -> & str"
---

The floating label a boxed field carries, or the empty string (#184).

One reader, used by the frame that draws the label and by the field that
shows it as its placeholder while it has not floated.

# Examples

```rust
// The frame draws the label; the field shows it as its placeholder until
// it floats.
```
