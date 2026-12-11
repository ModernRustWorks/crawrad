---
id: about-heading
kind: doc
target_file: src/about.rs
line_hint: 38
author: 
created: 
title: "heading"
tags: []
signature: "pub fn heading (& self) -> String"
---

Gives the heading, which is the product and its full version.

# Examples

```rust
use crawrad_project::about::About;

let about = About {
    version: "1.2.3",
    authors: "Example Author",
    license: "GPL-3.0-only",
    home: "https://example.invalid/crawrad",
    edition: "2024",
};
// All three numbers: this is where a bug report reads the version.
assert_eq!(about.heading(), "CrawRAD 1.2.3");
```
