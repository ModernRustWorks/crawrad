---
id: commands-remove-untracked
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "remove_untracked"
tags: []
signature: "pub fn remove_untracked (root : & Path , paths : & [String]) -> Result < () , String >"
---

Deletes those untracked files from the disk.

The other half of discarding, for files git has never seen. `git clean
--force` is git's own answer for them, so the person's excludes apply
as they would in a terminal.

Nothing anywhere has a copy of these files: not a commit, not the
index, not the stash.

# Errors

A phrase for the status bar, with git's own words in it.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
