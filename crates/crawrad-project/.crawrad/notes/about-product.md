---
id: about-product
kind: doc
target_file: src/about.rs
line_hint: 24
author: 
created: 
title: "About"
tags: []
signature: "pub struct About"
---

Holds what the IDE is, as the About box shows it.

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
assert_eq!(about.heading(), "CrawRAD 1.2.3");
```
