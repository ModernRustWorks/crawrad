---
id: pinned-source-said
kind: doc
target_file: src/pinned_source.rs
line_hint: 1
author: 
created: 
title: "said"
tags: []
signature: "pub fn said (pin : Option < & Pin >) -> String"
---

What New Project says about where the CrawRAD crates come from.

# Examples

```rust
use crawrad_project::pinned_source::said;

assert!(said(None).contains("by path"));
```
