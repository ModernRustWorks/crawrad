---
id: product-home-line
kind: doc
target_file: src/lib.rs
line_hint: 236
author: 
created: 
title: "home_line"
tags: []
signature: "pub fn home_line (& self) -> String"
---

Gives where CrawRAD lives, on its own line under the copyright.

# Examples

```rust
use crawrad_splash::Product;

let product = Product {
    version: "1.2.3",
    authors: "Example Author",
    license: "GPL-3.0-only",
    home: "  https://example.invalid/crawrad  ",
};
assert_eq!(product.home_line(), "https://example.invalid/crawrad");
// The copyright line is untouched: the address is NOT on it.
assert_eq!(product.footer(), "Copyright © Example Author · GPL-3.0-only");
```
