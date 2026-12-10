---
id: open
kind: doc
target_file: src/lib.rs
line_hint: 334
author: 
created: 
title: "open"
tags: []
signature: "pub fn open (product : Product , progress : fn () -> (usize , usize , usize))"
---

Opens the splash with the IDE's version and workspace metadata.

`progress` reads the shader counter: done, total, compiled.

# Examples

```rust,no_run
// spawns an OS splash window on a background thread
use crawrad_splash::{Product, open};

let product = Product {
    version: "1.2.3",
    authors: "Example Author",
    license: "GPL-3.0-only",
    home: "",
};
open(product, || (0, 0, 0));
```
