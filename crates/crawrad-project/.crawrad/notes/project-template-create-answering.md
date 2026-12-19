---
id: project-template-create-answering
kind: doc
target_file: src/project_template.rs
line_hint: 300
author: 
created: 
title: "create_answering"
tags: []
signature: "pub fn create_answering (folder : & std :: path :: Path , name : & str , template_id : & str , git_init : bool , framework : crawrad_codegen :: AlvoGerador , options : Option < & serde_json :: Value > ,) -> Result < PathBuf , String >"
---

Creates a project from `template_id` after parsing optional JSON `options`.

# Errors

Returns an error if `options` is not a string map, if any option id or value
is invalid for the template, or if writing the project fails.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_codegen::AlvoGerador;
use crawrad_project::project_template::create_answering;
use serde_json::json;

let opts = json!({ "players": "computer" });
let res = create_answering(Path::new("."), "pong_demo", "game_pong", false, AlvoGerador::Makepad, Some(&opts));
assert!(res.is_ok());
```
