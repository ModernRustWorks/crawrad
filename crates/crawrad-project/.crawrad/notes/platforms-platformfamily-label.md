---
id: platforms-platformfamily-label
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::label"
tags: []
signature: "pub const fn label (self) -> & 'static str"
---

What the IDE calls this family on screen.

# Examples

```rust
use crawrad_project::platforms::PlatformFamily;

assert_eq!(PlatformFamily::Web.label(), "WebAssembly");
```
