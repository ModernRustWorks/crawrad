---
id: project-template-templatecategory-row
kind: doc
target_file: src/project_template.rs
line_hint: 43
author: 
created: 
title: "TemplateCategory::row"
tags: []
signature: "pub fn row (self) -> usize"
---

Returns the 1-based row index in `CATEGORY_NAMES` for this category.

# Examples

```rust
use crawrad_project::project_template::{CATEGORY_NAMES, TemplateCategory};

let row = TemplateCategory::Games.row();
assert_eq!(CATEGORY_NAMES[row], "🎮  Games");
```
