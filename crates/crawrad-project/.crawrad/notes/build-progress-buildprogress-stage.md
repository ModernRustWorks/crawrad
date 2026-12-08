---
id: build-progress-buildprogress-stage
kind: doc
target_file: src/build_progress.rs
line_hint: 129
author: 
created: 
title: "stage"
tags: []
signature: "pub fn stage (& mut self , action : & str , what : & str)"
---

A step the IDE is doing itself, and cargo is not (#159).

A browser Run installs a target, builds, packages the page and starts a
server; only one of those speaks in cargo's voice, and the card used to
show `Running demo…` for all four.

# Examples

```rust
use crawrad_project::build_progress::BuildProgress;

let mut card = BuildProgress::new("Running", "demo", "cargo build");
card.stage("Packaging", "demo for the browser");
assert_eq!(card.headline(), "Running demo — Packaging demo for the browser");
```
