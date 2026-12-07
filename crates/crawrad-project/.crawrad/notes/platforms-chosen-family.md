---
id: platforms-chosen-family
kind: doc
target_file: src/platforms.rs
line_hint: 180
author: 
created: 
title: "chosen_family"
tags: []
signature: "pub fn chosen_family (member : & Path) -> PlatformFamily"
---

The platform family a project builds for right now (#182).

The remembered answer when there is one and the project still declares it;
otherwise the first family declared. A single-platform project has no
question to answer, so this is simply its family.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::{PlatformFamily, chosen_family};

// A folder with no project in it is a desktop project.
assert_eq!(
    chosen_family(Path::new("no-such-folder")),
    PlatformFamily::Desktop
);
```
