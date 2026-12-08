---
id: source-control-commit-by
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::commit_by"
tags: []
signature: "pub fn commit_by (& mut self , way : CommitWay) -> Result < String , String >"
---

Commits one of the ways the menu offers.

Amending is allowed with nothing staged -- rewording the last commit is
a real use of it -- so only the plain one needs something to carry.

# Errors

With the sentence from `blocked_for` when the commit is not allowed,
with a sentence naming the brick when the way is not wired yet, and
with git's own message when git refused.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
