---
id: language-set-current
kind: doc
target_file: src/language.rs
line_hint: 19
author: 
created: 
title: "set_current"
tags: []
signature: "pub fn set_current (lang : & str)"
---

Records `lang` as the language the app is in.

A generated form's `set_language` calls it; an empty string forgets the choice.

# Examples

```rust
use crawrad_runtime::language::{current, set_current};

set_current("es");
assert_eq!(current().as_deref(), Some("es"));
set_current("");
assert_eq!(current(), None);
```
