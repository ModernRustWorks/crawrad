---
id: commands-amend
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "amend"
tags: []
signature: "pub fn amend (root : & Path , message : & str) -> Result < String , String >"
---

Replaces the last commit with one that also carries what is staged.

It REWRITES history: the last commit's hash changes, so a commit already
pushed comes back as a conflict for whoever pulled it. The panel says so
before it offers this.

# Errors

A phrase for the status bar, with git's own words in it. A repository
with no commit yet has nothing to amend, and git says exactly that.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
