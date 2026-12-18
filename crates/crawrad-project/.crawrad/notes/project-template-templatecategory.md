---
id: project-template-templatecategory
kind: doc
target_file: src/project_template.rs
line_hint: 13
author: 
created: 
title: "TemplateCategory"
tags: []
signature: "pub enum TemplateCategory"
---

Built-in template categories shown in the New Project dialog.

# Examples

```rust
use crawrad_project::project_template::TemplateCategory;

assert_eq!(TemplateCategory::Desktop.row(), 1);
```
