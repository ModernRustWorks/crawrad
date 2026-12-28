---
id: web-run-webserver-gave-up
kind: doc
target_file: src/web_run.rs
line_hint: 590
author: 
created: 
title: "WebServer::gave_up"
tags: []
signature: "pub fn gave_up (& self)"
---

Says the build that was running came to nothing.

The page keeps the build it has. Without this the server went on answering
"a build is running", and the page went on asking, until the next build that
worked.

# Examples

```rust
// Driven through `WebServer` in `src/test/web_run/test.rs`.
```
