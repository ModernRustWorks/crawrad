---
id: navigation-land-on-handler
kind: doc
target_file: src/navigation.rs
line_hint: 354
author: 
created: 
title: "land_on_handler"
tags: []
signature: "pub fn land_on_handler(unit : & Path , handler : & str) -> (Option < PousoCodigo > , String)"
---

Where the caret lands on `handler` in `unit`, and what the status bar says.

# Examples

```rust
use std::path::Path;
use crawrad_host::navigation::land_on_handler;

let (landing, said) = land_on_handler(Path::new("missing/form_main.rs"), "on_click");
assert!(landing.is_none());
assert!(said.starts_with("on_click is not in"));
```
