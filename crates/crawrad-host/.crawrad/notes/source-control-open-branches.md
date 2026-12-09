---
id: source-control-open-branches
kind: doc
target_file: src/source_control.rs
line_hint: 560
author: 
created: 
title: "SourceControl::open_branches"
tags: []
signature: "pub fn open_branches (& mut self) -> Result < () , String >"
---

Opens the menu of branches, reading them from git first.

Read on opening and not kept: a branch made or deleted in a terminal beside
the IDE is the ordinary case, and a menu answering from a list it read
minutes ago offers a branch that is gone.

# Errors

Without a repository, and with git's own words when it could not be asked.
The menu then stays shut, because an empty menu says nothing about why.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
