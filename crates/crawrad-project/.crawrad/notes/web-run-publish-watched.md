---
id: web-run-publish-watched
kind: doc
target_file: src/web_run.rs
line_hint: 275
author: 
created: 
title: "publish_watched"
tags: []
signature: "pub fn publish_watched (root : & Path , package : & str , into : & Path , watch : & mut dyn FnMut (Step < '_ >) , stopped : & dyn Fn () -> bool) -> Result < PathBuf , String >"
---

Builds the page and puts it in `into`.

It tells `watch` every step as it happens, and stops when `stopped` says so.

A browser build is four steps and three of them are not cargo, which is why
`Step` exists at all (#159). Publishing adds a fifth, and a Run card that
goes quiet during a copy is a card that looks stuck.

# Errors

A phrase for the status bar, when the build fails or `into` has files of someone else.

# Examples

```rust
// Proved against a real build in `src/test/web_run/test.rs`.
```
