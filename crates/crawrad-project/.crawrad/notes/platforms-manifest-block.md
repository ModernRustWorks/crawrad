---
id: platforms-manifest-block
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "manifest_block"
tags: []
signature: "pub fn manifest_block (families : & [PlatformFamily]) -> String"
---

The `[package.metadata.crawrad]` block a project of these families carries.

Always the list, even for a single family, so a reader never has to care
which template wrote the project.

# Examples

```rust
use crawrad_project::platforms::{PlatformFamily, manifest_block};

let block = manifest_block(&[PlatformFamily::Desktop, PlatformFamily::Web]);
assert!(block.contains("platforms = [\"desktop\", \"web\"]"));
```
