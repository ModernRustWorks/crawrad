---
id: arrangement-tab-order
kind: doc
target_file: src/arrangement.rs
line_hint: 355
author: 
created: 
title: "tab_order"
tags: []
signature: "pub fn tab_order (doc : & Document , parent : & str) -> Vec < (NodeId , i64) >"
---

The tab order of what `parent` holds, in the sequence Tab will traverse.

# Examples

```rust
use crawrad_designer::arrangement::tab_order;
use crawrad_ir::Document;

let doc = Document::new("form", "Form");
assert!(tab_order(&doc, "form").is_empty());
```
