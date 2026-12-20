---
id: hostmodel-editor-edits
kind: doc
target_file: src/lib.rs
line_hint: 978
author: 
created: 
title: "HostModel::editor_edits"
tags: []
signature: "pub fn editor_edits (& self) -> impl Iterator < Item = (& Path , & str) >"
---

The unsaved editor buffers as `(file, text)` pairs, borrowed.

The recovery copies take exactly this shape, and they are written from two
places: the periodic tick and the moment the graphics device is lost (#363).
One iterator here keeps both from rebuilding it by hand.

# Examples

```rust
use crawrad_host::HostModel;
use std::path::Path;

let mut host = HostModel::default();
host.editor_buffers_mut().insert("a.rs".into(), "text".into());
let edits: Vec<_> = host.editor_edits().collect();
assert_eq!(edits, [(Path::new("a.rs"), "text")]);
```
