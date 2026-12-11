---
id: about-rows
kind: doc
target_file: src/about.rs
line_hint: 85
author: 
created: 
title: "rows"
tags: []
signature: "pub fn rows (& self) -> Vec < (String , String) >"
---

Gives the rows as a view takes them: a name, and what it says.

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
assert_eq!(about.rows()[0], ("Copyright".to_string(), "© Example Author".to_string()));
```
