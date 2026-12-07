---
id: platforms-is-multi-platform-member
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "is_multi_platform_member"
tags: []
signature: "pub fn is_multi_platform_member (member : & Path) -> bool"
---

Whether a package is written for more than one platform family.

That is what makes Run and Build have to ask which one.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::is_multi_platform_member;

assert!(!is_multi_platform_member(Path::new("no-such-folder")));
```
