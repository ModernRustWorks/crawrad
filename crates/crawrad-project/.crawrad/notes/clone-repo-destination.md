---
id: clone-repo-destination
kind: doc
target_file: src/clone_repo.rs
line_hint: 1
author: 
created: 
title: "destination"
tags: []
signature: "pub fn destination (url : & str , parent : & str) -> Result < PathBuf , String >"
---

Where the clone lands: a folder named after the repository, in `parent`.

# Errors

When the address names nothing, `parent` is not a whole path, or the folder is
already there. The text says which, ready for the dialog.

# Examples

```rust
use crawrad_project::clone_repo::destination;

let parent = std::env::temp_dir().join("crawrad-doc-no-such-parent");
let dest = destination("a/my-app.git", &parent.display().to_string());
assert_eq!(dest, Ok(parent.join("my-app")));
assert!(destination("a/my-app.git", "").is_err());
```
