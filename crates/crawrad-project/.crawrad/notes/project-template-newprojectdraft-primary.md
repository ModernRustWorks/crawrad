---
id: project-template-newprojectdraft-primary
kind: doc
target_file: src/project_template.rs
line_hint: 1134
author: 
created: 
title: "NewProjectDraft::primary"
tags: []
signature: "pub fn primary (& self) -> Primary"
---

Decides what the primary button does in the current dialog state.

# Examples

```rust
use crawrad_project::project_template::{NewProjectDraft, Primary, template_index};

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
assert_eq!(draft.primary(), Primary::OpenWizard);
```
