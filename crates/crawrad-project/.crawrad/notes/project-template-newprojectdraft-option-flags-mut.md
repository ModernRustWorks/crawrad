---
id: project-template-newprojectdraft-option-flags-mut
kind: doc
target_file: src/project_template.rs
line_hint: 1
author: 
created: 
title: "NewProjectDraft::option_flags_mut"
tags: []
signature: "pub fn option_flags_mut (& mut self) -> [& mut bool ; 4]"
---

The four GUI option flags, to set: example, live-reload, menu, tracing.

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
*draft.option_flags_mut()[3] = true;
assert!(draft.opt_tracing);
```
