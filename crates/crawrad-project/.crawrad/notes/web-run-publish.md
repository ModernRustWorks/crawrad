---
id: web-run-publish
kind: doc
target_file: src/web_run.rs
line_hint: 265
author: 
created: 
title: "publish"
tags: []
signature: "pub fn publish (root : & Path , package : & str , into : & Path) -> Result < PathBuf , String >"
---

Publishes a web project as a plain folder, ready for any static host.

It is the page the dev server already serves, copied out of `target/` to
somewhere the person keeps: `index.html`, the `.wasm`, the JavaScript that
loads it, and every `resources/` folder the build gathered. Nothing of ours
runs in the middle, which is the whole point of #156.

The folder is emptied first, and only when it is ours to empty -- see
[`PUBLISH_MARKER`].

# Errors

With the build's own words when the build failed, and with a sentence of
ours when the folder belongs to somebody else.

# Examples

```rust
// Proved against a real build in `src/test/web_run/test.rs`.
```
