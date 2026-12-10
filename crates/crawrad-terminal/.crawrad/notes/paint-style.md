---
id: paint-style
kind: doc
target_file: src/paint.rs
line_hint: 127
author: 
created: 
title: "Style"
tags: []
signature: "pub struct Style"
---

How one stretch of text is drawn.

`inverse` and `hidden` are not here: they are already in [`Style::ink`] and
[`Style::paper`], which is what makes them impossible to forget.

# Examples

```rust
use crawrad_terminal::paint::{Ink, Style, Underline};

let plain = Style::default();
assert_eq!((plain.ink, plain.paper), (Ink::Foreground, Ink::Background));
assert_eq!(plain.underline, Underline::None);
assert!(!plain.bold);
```
