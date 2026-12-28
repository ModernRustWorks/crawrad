---
id: targets-shared-face-consts
kind: doc
target_file: src/targets/shared.rs
line_hint: 1
author: 
created: 
title: "face_consts"
tags: []
signature: "pub fn face_consts (doc : & crawrad_ir :: Document , code : & str) -> String"
---

The form's bold and italic, for the controls whose `ParentFont` is on.

# Examples

```rust
use crawrad_codegen::targets::shared::face_consts;
use crawrad_ir::Document;

let doc = Document::new("form", "Form");
assert!(face_consts(&doc, "").is_empty());
assert!(face_consts(&doc, "CRAWRAD_FORM_FONT_SIZE").contains("BOLD: bool = false"));
```
