---
id: project-tool-create-form
kind: doc
target_file: src/project_tool.rs
line_hint: 35
author: 
created: 
title: "create_form"
tags: []
signature: "pub fn create_form (root : Option < PathBuf > , args : & Value , create : impl FnOnce (& Path , & str) -> Result < (PathBuf , Option < String >) , String > ,) -> (Answer , Option < PathBuf >)"
---

Creates a form document and companion unit file in the project folder.

`project.create_form`: asks `create` for the form in the folder and answers
with where it went; the form's path too, for the shell to open in the designer.
`create` gives the path and, when the code could not come with it, why.

# Examples

```rust
use crawrad_mcp::project_tool::create_form;
use serde_json::json;

let (ans, path) = create_form(None, &json!({ "name": "MainForm" }), |_, _| {
    unreachable!("without a project nothing is created")
});
assert_eq!(ans.1, "error");
assert!(path.is_none());
```
