---
id: creation-create-from-template
kind: doc
target_file: src/creation.rs
line_hint: 1
author: 
created: 
title: "create_from_template"
tags: []
signature: "pub fn create_from_template (job : crate :: project_template :: TemplateJob , report : impl Fn (CreationStep) ,) -> Result < CreatedProject , workspace :: Refusal >"
---

Creates a built-in template's project, reporting each step as it starts.

# Errors

The template refused (folder not empty, an answer it does not take…), as a `workspace::Refusal`.

# Examples

```rust
use crawrad_project::creation::create_from_template;
use crawrad_project::project_template::{ProjectTemplateOptions, TemplateJob};

let folder = std::env::temp_dir().join(format!("crawrad_doc_from_template_{}", std::process::id()));
let _ = std::fs::remove_dir_all(&folder);
std::fs::create_dir_all(&folder).unwrap();
let mut options = ProjectTemplateOptions::default();
options.answers.insert("players".into(), "three".into());
let job = TemplateJob {
    add_to: None,
    folder: folder.clone(),
    name: "pong".into(),
    template_id: "game_pong",
    git_init: false,
    options,
};
let refused = create_from_template(job, |_| {});
assert!(refused.unwrap_err().phrase.contains("two or computer"));
let _ = std::fs::remove_dir_all(&folder);
```
