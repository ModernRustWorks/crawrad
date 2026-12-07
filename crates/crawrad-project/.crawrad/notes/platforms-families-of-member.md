---
id: platforms-families-of-member
kind: doc
target_file: src/platforms.rs
line_hint: 1
author: 
created: 
title: "families_of_member"
tags: []
signature: "pub fn families_of_member (member : & Path) -> Vec < PlatformFamily >"
---

The platform families a package declares.

Read from the `Cargo.toml` of the package at `member`.

A project that says nothing is a desktop project, which is what every
template but the Web App produces.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::{PlatformFamily, families_of_member};

// A folder with no manifest still has to open.
assert_eq!(
    families_of_member(Path::new("no-such-folder")),
    vec![PlatformFamily::Desktop]
);
```
