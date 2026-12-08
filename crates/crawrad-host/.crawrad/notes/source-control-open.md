---
id: source-control-open
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::open"
tags: []
signature: "pub fn open (& mut self , folder : & Path) -> Result < () , String >"
---

Points the panel at a folder and reads what git says about it.

A folder outside a repository is not an error: the panel says so and
every action refuses. That is the ordinary state of a new project
before `git init`.

# Errors

When the folder IS in a repository and git could not be asked.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
