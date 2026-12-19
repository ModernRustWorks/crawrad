---
id: web-run-publish-member
kind: doc
target_file: src/web_run.rs
line_hint: 325
author: 
created: 
title: "publish_member"
tags: []
signature: "pub fn publish_member(root : Option < & Path > , member : Option < & Path >) -> String"
---

Publishes the web member into `<member>/publish`; returns a status line.

# Examples

```rust
use crawrad_project::web_run::publish_member;

let msg = publish_member(None, None);
assert!(msg.contains("no Cargo project open"));
```
