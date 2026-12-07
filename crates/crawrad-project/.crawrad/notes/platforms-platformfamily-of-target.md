---
id: platforms-platformfamily-of-target
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::of_target"
tags: []
signature: "pub fn of_target (target : TargetPlatform) -> Self"
---

The family a build target belongs to. Every target belongs to exactly one.

# Examples

```rust
use crawrad_project::build_settings::TargetPlatform;
use crawrad_project::platforms::PlatformFamily;

assert_eq!(
    PlatformFamily::of_target(TargetPlatform::Wasm32),
    PlatformFamily::Web
);
```
