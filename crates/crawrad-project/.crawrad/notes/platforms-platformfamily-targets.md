---
id: platforms-platformfamily-targets
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::targets"
tags: []
signature: "pub const fn targets (family : PlatformFamily) -> & 'static [TargetPlatform]"
---

The build targets this family covers.

# Examples

```rust
use crawrad_project::build_settings::TargetPlatform;
use crawrad_project::platforms::{PlatformFamily, targets};

assert_eq!(targets(PlatformFamily::Web), &[TargetPlatform::Wasm32]);
```
