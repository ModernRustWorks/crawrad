---
id: clone-repo-folder-name
kind: doc
target_file: src/clone_repo.rs
line_hint: 1
author: 
created: 
title: "folder_name"
tags: []
signature: "pub fn folder_name (url : & str) -> Result < String , String >"
---

The folder a repository clones into: the last part of its address.

# Errors

When the address is empty, names nothing, or starts with `-`, which git would
read as an option.

# Examples

```rust
use crawrad_project::clone_repo::folder_name;

let name = folder_name("https://example.com/someone/my-app.git");
assert_eq!(name.as_deref(), Ok("my-app"));
assert!(folder_name("--upload-pack=x").is_err());
```
