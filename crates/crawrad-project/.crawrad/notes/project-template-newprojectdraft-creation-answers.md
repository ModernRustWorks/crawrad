---
id: project-template-newprojectdraft-creation-answers
kind: doc
target_file: src/project_template.rs
line_hint: 1197
author: 
created: 
title: "NewProjectDraft::creation_answers"
tags: []
signature: "pub fn creation_answers (& self) -> crate :: template_options :: Answers"
---

Returns the template option answers to use for project creation.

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
assert!(draft.creation_answers().is_empty());
```
