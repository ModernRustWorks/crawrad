---
id: clone-repo-failure
kind: doc
target_file: src/clone_repo.rs
line_hint: 1
author: 
created: 
title: "failure"
tags: []
signature: "pub fn failure (stderr : & str) -> String"
---

Git's own words for a failure, without the progress around them.

# Examples

```rust
use crawrad_project::clone_repo::failure;

let said = "Cloning into 'x'...\nfatal: repository not found";
assert_eq!(failure(said), "fatal: repository not found");
```
