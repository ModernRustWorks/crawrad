---
id: commands-stage
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "stage"
tags: []
signature: "pub fn stage (root : & Path , paths : & [String]) -> Result < () , String >"
---

Stages the paths, so the next commit carries them (#153).

`--all` is what makes a missing file a staged DELETION rather than an
error, and a deletion is the ordinary thing to stage.

# Errors

A phrase for the status bar, with git's own words in it.

# Examples

```rust
// It runs git; the proof is a real repository in
// `src/test/commands/test.rs`.
```
