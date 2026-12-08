---
id: commands-last-commit
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "last_commit"
tags: []
signature: "pub fn last_commit (root : & Path) -> Result < String , String >"
---

The subject line of the last commit, for the panel to show (#153).

# Errors

A phrase for the status bar; a repository before its first commit has
no last commit, and that is one of them.

# Examples

```rust
// It runs git; see `src/test/commands/test.rs`.
```
