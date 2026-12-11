---
id: layout
kind: doc
target_file: src/lib.rs
line_hint: 214
author: 
created: 
title: "layout"
tags: []
signature: "pub fn layout (steps : & Steps , shaders : ShaderCount , product : Product) -> Frame"
---

Everything painted over the picture, for these steps and product.

# Examples

```rust
use crawrad_splash::{Product, ShaderCount, Steps, layout};

let steps = Steps::default();
let product = Product {
    version: "1.2.3",
    authors: "Example Author",
    license: "GPL-3.0-only",
    home: "",
};
let frame = layout(&steps, ShaderCount::default(), product);
assert!(!frame.texts.is_empty());
```
