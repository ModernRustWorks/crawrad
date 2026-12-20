---
id: addition-kind
kind: doc
target_file: src/lib.rs
line_hint: 98
author: 
created: 
title: "AdditionKind"
tags: []
signature: "pub enum AdditionKind"
---

What an [`Adicao`] declares: a handler `fn` or the form's data `struct`.

# Examples

```rust
use crawrad_codegen::AdditionKind;

assert_eq!(AdditionKind::default(), AdditionKind::Function);
```
