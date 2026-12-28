---
id: web-run-webserver-rebuilt
kind: doc
target_file: src/web_run.rs
line_hint: 1
author: 
created: 
title: "WebServer::rebuilt"
tags: []
signature: "pub fn rebuilt (& self)"
---

Says a new build is on disk, which makes the page reload itself.

The generation is what the page compares against. It does not matter what
the number is, only that it is not the one the page was given — which is why
this counts rather than sets, and why a page that missed one change still
reloads on the next poll.

# Examples

```rust
// Driven through `WebRun` in `src/test/web_run/test.rs`.
```
