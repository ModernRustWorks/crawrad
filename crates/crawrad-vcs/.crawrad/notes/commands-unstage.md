---
id: commands-unstage
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "unstage"
tags: []
signature: "pub fn unstage (root : & Path , paths : & [String]) -> Result < () , String >"
---

Takes the paths out of the next commit, leaving the files alone (#153).

`git restore --staged` and not `git reset`: it says what it does and
cannot be confused with the `--hard` that throws work away. Before the
first commit there is no HEAD to restore the index from, and that case
unstages with `rm --cached` instead.

# Errors

A phrase for the status bar, with git's own words in it.

# Examples

```rust
// It runs git; see `src/test/commands/test.rs`.
```
