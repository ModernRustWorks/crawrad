---
id: workspace-inside-git-repository
kind: doc
target_file: src/workspace.rs
line_hint: 2306
author: 
created: 
title: "inside_git_repository"
tags: []
signature: "pub fn inside_git_repository (folder : & Path) -> bool"
---

Whether `folder` is inside a git repository: a `.git` on the way up.

New Project runs `git init` only outside one: it used to look for `.git`
in the new workspace's own root alone, so a project made in a subfolder
of a repository got a repository nested inside it. The New Project dialog
asks the same question to say so on its git box (#368). A `.git` FILE
counts too: that is what a worktree has.

# Examples

```rust
use crawrad_project::workspace::inside_git_repository;

let base = std::env::temp_dir().join(format!("crawrad-doc-git-{}", std::process::id()));
std::fs::create_dir_all(base.join(".git")).unwrap();
std::fs::create_dir_all(base.join("deep/sub")).unwrap();
assert!(inside_git_repository(&base.join("deep/sub")));
std::fs::remove_dir_all(&base).unwrap();
```
