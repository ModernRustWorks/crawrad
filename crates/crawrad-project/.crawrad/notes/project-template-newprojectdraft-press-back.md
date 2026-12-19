---
id: project-template-newprojectdraft-press-back
kind: doc
target_file: src/project_template.rs
line_hint: 1173
author: 
created: 
title: "NewProjectDraft::press_back"
tags: []
signature: "pub fn press_back (& mut self)"
---

Moves back in the wizard, or closes it on step 0 while keeping answers.

# Examples

```rust
use crawrad_project::project_template::{NewProjectDraft, template_index};

let mut draft = NewProjectDraft {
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
draft.press_primary();
draft.press_back();
assert!(draft.wizard.is_none());
```
