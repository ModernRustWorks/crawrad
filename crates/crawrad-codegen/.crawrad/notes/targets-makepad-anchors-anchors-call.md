---
id: targets-makepad-anchors-anchors-call
kind: doc
target_file: src/targets/makepad/anchors.rs
line_hint: 45
author: 
created: 
title: "anchors_call"
tags: []
signature: "pub fn anchors_call (reg : & Registry , doc : & Document , synced : & [& Node] , needs_sync : bool ,) -> Result < Placing , Erro >"
---

What the generated screen needs to place its `synced` controls.

Everything is empty for a form with no control. `needs_sync` asks for a whole
sync when the window changes, for controls drawn again at their new size.

# Examples

```rust
use crawrad_codegen::targets::makepad::anchors::anchors_call;
use crawrad_ir::Document;
use crawrad_registry::Registry;

let reg = Registry::builtin();
let doc = Document::new("MainForm", "Form");
let placing = anchors_call(&reg, &doc, &[], false).unwrap();
assert!(placing.table.is_empty() && placing.method.is_empty());
```

# Errors

Returns an error if an identifier name is invalid.
