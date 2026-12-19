---
id: project-template-newprojectdraft-wizard-go
kind: doc
target_file: src/project_template.rs
line_hint: 1
author: 
created: 
title: "NewProjectDraft::wizard_go"
tags: []
signature: "pub fn wizard_go (& mut self , step : usize) -> bool"
---

Goes to wizard step `step`; `true` when a wizard is open to take it.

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
assert!(!draft.wizard_go(1));
draft.press_primary();
assert!(draft.wizard_go(1));
assert_eq!(draft.wizard.as_ref().unwrap().step(), 1);
```
