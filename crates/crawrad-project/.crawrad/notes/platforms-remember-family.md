---
id: platforms-remember-family
kind: doc
target_file: src/platforms.rs
line_hint: 200
author: 
created: 
title: "remember_family"
tags: []
signature: "pub fn remember_family (member : & Path , family : PlatformFamily) -> Result < () , String >"
---

Remembers which platform a project is being built for (#182).

It is the default for the next Run and the next Build.

Written inside the project (`.crawrad/platform.txt`), because the person
expects to reopen it tomorrow and still be building for what they chose
today.

# Errors

A phrase for the status bar: a family the project does not declare, or the
write failing.

# Examples

```rust
use std::path::Path;
use crawrad_project::platforms::{PlatformFamily, remember_family};

// A project that does not declare the browser refuses the answer.
assert!(remember_family(Path::new("no-such-folder"), PlatformFamily::Web).is_err());
```
