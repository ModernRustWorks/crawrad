---
id: source-control-commit
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::commit"
tags: []
signature: "pub fn commit (& mut self) -> Result < String , String >"
---

Commits what is staged, clears the message and asks git again.

Returns what git printed about the new commit, so the panel shows git's
own words rather than a sentence of ours claiming it worked.

# Errors

With the sentence from `blocked` when the commit is not allowed, and
with git's own message when git refused.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
