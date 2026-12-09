---
id: commands-branches
kind: doc
target_file: src/commands.rs
line_hint: 271
author: 
created: 
title: "branches"
tags: []
signature: "pub fn branches (root : & Path) -> Result < Vec < String > , String >"
---

The branches of this repository, as git orders them.

`for-each-ref` and not `branch`: `git branch` writes for a person — a `*`
beside the current one, columns, and colour when it thinks it is talking to a
terminal — and a parser of that is a parser of a display. This asks for the
names alone, which is what a menu needs.

Local heads only. A remote-tracking branch is not something to check out by
name; what to do with one is a brick of its own.

A repository before its first commit answers with an EMPTY list rather than
an error: the branch exists, it is just unborn, and the panel already says
so.

# Errors

A phrase for the status bar, in git's own words, when the repository cannot
be read at all.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
