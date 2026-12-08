---
id: commands-pull
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "pull"
tags: []
signature: "pub fn pull (root : & Path) -> Result < String , String >"
---

Brings the upstream in, without a merge commit of its own.

`--rebase`, and not a plain pull: a merge commit for every pull is the
history nobody asked for, and the panel has no place to show a merge
message. A conflict stops the rebase and the panel's merge list fills
up, which is the state it already knows how to show.

# Errors

A phrase for the status bar, with git's own words in it -- including
the one that says the rebase stopped on a conflict.

# Examples

```rust
// Proved against a real repository with a local remote in
// `src/test/commands/test.rs`.
```
