---
id: about-fact
kind: doc
target_file: src/about.rs
line_hint: 10
author: 
created: 
title: "Fact"
tags: []
signature: "pub struct Fact"
---

Holds one line of the About box: what it is, and what it says.

# Examples

```rust
use crawrad_project::about::Fact;

let fact = Fact { name: "License".to_string(), said: "GPL-3.0-only".to_string() };
assert_eq!(fact.said, "GPL-3.0-only");
```
