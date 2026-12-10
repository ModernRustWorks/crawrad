---
id: about-facts
kind: doc
target_file: src/about.rs
line_hint: 50
author: 
created: 
title: "facts"
tags: []
signature: "pub fn facts (& self) -> Vec < Fact >"
---

Gives the rows of the About box, in the order they are read.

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
let facts = about.facts();
assert_eq!(facts[0].name, "Copyright");
assert_eq!(facts[0].said, "© Example Author");
assert_eq!(facts[2].said, "https://example.invalid/crawrad");
```
