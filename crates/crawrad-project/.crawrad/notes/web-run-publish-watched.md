---
id: web-run-publish-watched
kind: doc
target_file: src/web_run.rs
line_hint: 275
author: 
created: 
title: "publish_watched"
tags: []
signature: "pub fn publish_watched (root : & Path , package : & str , into : & Path , watch : & mut dyn FnMut (Step < '_ >)) -> Result < PathBuf , String >"
---

The same as [`publish`], telling `watch` every step as it happens.

A browser build is four steps and three of them are not cargo, which is why
`Step` exists at all (#159). Publishing adds a fifth, and a Run card that
goes quiet during a copy is a card that looks stuck.

# Errors

As [`publish`].

# Examples

```rust
// Proved against a real build in `src/test/web_run/test.rs`.
```
