---
id: project-template-create-or-add-with-options
kind: doc
target_file: src/project_template.rs
line_hint: 936
author: 
created: 
title: "create_or_add_with_options"
tags: []
signature: "pub fn create_or_add_with_options (add_to : Option < & std :: path :: Path > , folder : & std :: path :: Path , name : & str , template_id : & str , git_init : bool , options : ProjectTemplateOptions) -> Result < PathBuf , String >"
---

Creates a new workspace or adds a member project using `options`.

# Errors

Returns an error if validation fails, if the target folder is non-empty, or
if writing project files fails.

# Examples

```rust
use crawrad_project::project_template::{ProjectTemplateOptions, create_or_add_with_options};

let dir = std::env::temp_dir().join("crawrad-note-create-or-add-opts");
let _ = std::fs::remove_dir_all(&dir);
let created = create_or_add_with_options(
    None,
    &dir,
    "demo",
    "console_app",
    false,
    ProjectTemplateOptions::default(),
).unwrap();
assert!(created.join("Cargo.toml").is_file());
let _ = std::fs::remove_dir_all(&dir);
```
