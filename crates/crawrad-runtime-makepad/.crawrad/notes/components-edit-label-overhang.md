---
id: components-edit-label-overhang
kind: doc
target_file: src/components/edit.rs
line_hint: 44
author: 
created: 
title: "label_overhang"
tags: []
signature: "pub fn label_overhang (c : & MakepadCtl , points : f32 , text : & str) -> f32"
---

How far above its box a text field draws (#33), in px.

Half the floating label's line, when there is one floating: no label or an
empty field means nothing floats and nothing needs the room. The three classes
that carry the label answer with this.

# Examples

```ignore
let over = label_overhang(c, 10.0, &c.text);
```
