---
id: commands-remotes
kind: doc
target_file: src/commands.rs
line_hint: 330
author: 
created: 
title: "remotes"
tags: []
signature: "pub fn remotes (root : & Path) -> Result < Vec < String > , String >"
---

The remotes this repository knows, in git's own order.

`git remote` with no argument: the names alone, one per line. `-v` would add
the URLs and two lines per remote, which is a display to parse rather than a
list to read.

An empty list is not an error. A repository with no remote is a working
repository — it is the state a `git init` leaves behind — and knowing that is
exactly what lets the panel refuse a push with a sentence instead of handing
over git's `fatal: No configured push destination`.

The panel needs this only when a branch has no upstream: it has to know which
remote to publish to, and git will not guess when there is more than one.

# Errors

A phrase for the status bar, in git's own words, when the repository cannot
be read at all.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
