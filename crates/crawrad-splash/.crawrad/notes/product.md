---
id: product
kind: doc
target_file: src/lib.rs
line_hint: 137
author: 
created: 
title: "Product"
tags: []
signature: "pub struct Product"
---

Product identity handed in by the shipped IDE binary.

Carries the IDE binary's own version (never this crate's), plus the workspace
authors and licence.

# Examples

```rust
use crawrad_splash::Product;

let product = Product {
    version: "1.2.3",
    authors: "Example Author",
    license: "GPL-3.0-only",
    home: "https://example.invalid/crawrad",
};
// The splash shows major and minor only: the patch is noise on a welcome
// screen. A string that is not `major.minor.patch` passes through untouched.
assert_eq!(product.title(), "CrawRAD 1.2");
// The address has a line of its own; the copyright line is unchanged.
assert_eq!(product.footer(), "Copyright © Example Author · GPL-3.0-only");
assert_eq!(product.home_line(), "https://example.invalid/crawrad");
```
