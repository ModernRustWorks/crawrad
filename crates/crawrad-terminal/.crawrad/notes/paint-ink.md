---
id: paint-ink
kind: doc
target_file: src/paint.rs
line_hint: 41
author: 
created: 
title: "Ink"
tags: []
signature: "pub enum Ink"
---

Where a cell's colour comes from.

# Examples

```rust
use crawrad_terminal::paint::Ink;

assert_eq!(Ink::of_index(1), Ink::Slot(1));
assert_eq!(Ink::of_index(16), Ink::Rgb { red: 0, green: 0, blue: 0 });
```
