---
id: status-repo-root
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "repo_root"
tags: []
signature: "pub fn repo_root (inside : & Path) -> Option < PathBuf >"
---

The root of the repository the path is in, if any (#153).

Asked of git and not found by walking up looking for `.git`: a
worktree's `.git` is a FILE, a submodule's points elsewhere, and
`GIT_DIR` can say something else entirely.

# Examples

```rust
// It runs git, so the proof is the real repository built in
// `src/test/status/test.rs`.
```
