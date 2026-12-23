---
id: language-rename
kind: doc
target_file: src/language.rs
line_hint: 25
author: 
created: 
title: "rename"
tags: []
signature: "pub fn rename < 'a > (texts : impl IntoIterator < Item = & 'a mut String > , names : & [[& str ; 3]])"
---

Puts the items of a list in another language, where they are.

Each name is the English text, the one shown until now and the one to show. The
order, the selection and the items the program added stay as they are.

# Examples

```rust
use crawrad_runtime::language::rename;

let mut items = ["Somar", "Mine"].map(String::from);
rename(&mut items, &[["Add", "Somar", "Sumar"]]);
assert_eq!(items, ["Sumar", "Mine"]);
```
