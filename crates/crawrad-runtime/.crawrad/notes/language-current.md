---
id: language-current
kind: doc
target_file: src/language.rs
line_hint: 13
author: 
created: 
title: "current"
tags: []
signature: "pub fn current () -> Option < String >"
---

The language the app was last put in, if a form chose one.

`None` while no form has chosen one.

A generated form starts in `current()` when there is one, so a screen opened
after the user switched languages opens in the new language; before any
choice it falls back to the app's start language (`CRAWRAD_LANG`, else the
system's, else English).

# Examples

```rust
use crawrad_runtime::language::{current, set_current};

set_current("pt-BR");
assert_eq!(current().as_deref(), Some("pt-BR"));
```
