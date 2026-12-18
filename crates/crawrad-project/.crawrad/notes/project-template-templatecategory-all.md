---
id: project-template-templatecategory-all
kind: doc
target_file: src/project_template.rs
line_hint: 29
author: 
created: 
title: "TemplateCategory::ALL"
tags: []
signature: "pub const ALL : [TemplateCategory ; 9] = [Self :: Desktop , Self :: Console , Self :: WebAssembly , Self :: Mobile , Self :: Games , Self :: Library , Self :: Embedded , Self :: Examples , Self :: More ,]"
---

All built-in categories in dialog row order.

# Examples

```rust
use crawrad_project::project_template::TemplateCategory;

assert_eq!(TemplateCategory::ALL.len(), 9);
assert_eq!(TemplateCategory::ALL[4], TemplateCategory::Games);
```
