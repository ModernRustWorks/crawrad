---
id: paint-underline
kind: doc
target_file: src/paint.rs
line_hint: 111
author: 
created: 
title: "Underline"
tags: []
signature: "pub enum Underline"
---

Which of the five underlines a cell asks for.

They are told apart because they MEAN different things: a dotted or curled
underline is how a program marks a word it is unsure of, and drawing all
five as one straight line loses that.

# Examples

```rust
use crawrad_terminal::paint::Underline;

assert_eq!(Underline::default(), Underline::None);
```
