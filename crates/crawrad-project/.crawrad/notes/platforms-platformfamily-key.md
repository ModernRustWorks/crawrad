---
id: platforms-platformfamily-key
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::key"
tags: []
signature: "pub const fn key (self) -> & 'static str"
---

The word written into the project's `Cargo.toml`.

This is persisted data: a project on disk names its platforms with these
words, so changing one changes what an existing project means.

# Examples

```rust
use crawrad_project::platforms::PlatformFamily;

assert_eq!(PlatformFamily::Web.key(), "web");
```
