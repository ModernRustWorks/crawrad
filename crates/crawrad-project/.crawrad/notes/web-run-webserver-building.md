---
id: web-run-webserver-building
kind: doc
target_file: src/web_run.rs
line_hint: 1
author: 
created: 
title: "WebServer::building"
tags: []
signature: "pub fn building (& self)"
---

Says a rebuild has begun, so the page writes it in its own title.

`auto_reload.js` answers a `build_start` by putting "Rebuilding
application..." in the tab and going back to waiting. The person sees that
their save was heard before the page changes, which is the difference
between a slow reload and a reload that never comes.

# Examples

```rust
// Driven through `WebRun` in `src/test/web_run/test.rs`.
```
