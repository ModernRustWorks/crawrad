---
id: project-template-newprojectdraft-creation-options
kind: doc
target_file: src/project_template.rs
line_hint: 1
author: 
created: 
title: "NewProjectDraft::creation_options"
tags: []
signature: "pub fn creation_options (& self , framework : crawrad_codegen :: AlvoGerador) -> ProjectTemplateOptions"
---

The creation options: `framework` plus the answers given.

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
draft.wizard_choose(1);
let options = draft.creation_options(Default::default());
assert_eq!(options.answers["players"], "computer");
```
