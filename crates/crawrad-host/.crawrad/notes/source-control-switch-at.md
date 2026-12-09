---
id: source-control-switch-at
kind: doc
target_file: src/source_control.rs
line_hint: 560
author: 
created: 
title: "SourceControl::switch_at"
tags: []
signature: "pub fn switch_at (& mut self , at : usize) -> Result < String , String >"
---

Moves to the branch the menu row at that index names.

The branch already checked out answers "already on <name>" and runs no git:
git would say so too, and more obscurely.

# Errors

With git's own words — above all the refusal about work that would be lost,
which only the person can resolve — and with nothing to say when the index is
past the menu: a row that is not there was not pressed.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
