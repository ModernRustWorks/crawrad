---
id: project-template-newprojectdraft-template-job
kind: doc
target_file: src/project_template.rs
line_hint: 1
author: 
created: 
title: "NewProjectDraft::template_job"
tags: []
signature: "pub fn template_job (& self , template_id : & 'static str , folder : & Path , name : & str) -> TemplateJob"
---

The creation of `template_id` as `name` in `folder`, with this draft's choices.

# Examples

```rust
use crawrad_project::project_template::{NewProjectDraft, template_index};

let draft = NewProjectDraft {
    categoria_filtro: 5,
    template_selecionado: template_index("game_pong").unwrap(),
    busca: String::new(),
    framework: Default::default(),
    nome: "pong".to_string(),
    pasta: None,
    git_init: true,
    favoritos: Default::default(),
    opt_example: false,
    opt_livereload: false,
    opt_menu: false,
    opt_tracing: false,
    fonte_templates: 0,
    add_to: None,
    folder_refusal: None,
    custom: None,
    wizard: None,
    answers: Default::default(),
};
let job = draft.template_job("game_pong", std::path::Path::new("games"), "pong");
assert_eq!(job.template_id, "game_pong");
assert_eq!(job.folder, std::path::Path::new("games"));
```
