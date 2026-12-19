---
id: project-template-primary
kind: doc
target_file: src/project_template.rs
line_hint: 1126
author: 
created: 
title: "Primary"
tags: []
signature: "pub enum Primary"
---

Primary button decision for the New Project dialog.

# Examples

```rust
use crawrad_project::project_template::Primary;

assert_ne!(Primary::Create, Primary::OpenWizard);
```
