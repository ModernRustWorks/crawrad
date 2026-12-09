---
id: commands-switch-new
kind: doc
target_file: src/commands.rs
line_hint: 302
author: 
created: 
title: "switch_new"
tags: []
signature: "pub fn switch_new (root : & Path , branch : & str) -> Result < String , String >"
---

Starts a branch here, and moves to it.

The new branch grows from the commit the work is on now, which is what
"create a branch" means from inside a panel showing that work.

# Errors

git's own words: a name already taken, a name git will not accept, or a
repository with no commit to branch from.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
