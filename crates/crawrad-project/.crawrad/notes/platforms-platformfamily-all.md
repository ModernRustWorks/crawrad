---
id: platforms-platformfamily-all
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "PlatformFamily::ALL"
tags: []
signature: "pub const ALL : & 'static [Self] = & [Self :: Desktop , Self :: Web , Self :: Mobile]"
---

Every platform family the IDE knows, in the order a Run menu offers them.

# Examples

```rust
use crawrad_project::platforms::PlatformFamily;

assert!(PlatformFamily::ALL.contains(&PlatformFamily::Web));
```
