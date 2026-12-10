---
id: paint-style-of-cell
kind: doc
target_file: src/paint.rs
line_hint: 160
author: 
created: 
title: "Style::of_cell"
tags: []
signature: "pub fn of_cell (cell : & Cell) -> Style"
---

The style **one cell** asks for, inverse and hidden already resolved.

# Examples

```rust
use alacritty_terminal::term::cell::Cell;

use crawrad_terminal::paint::{Ink, Style};

let plain = Style::of_cell(&Cell::default());
assert_eq!(plain.ink, Ink::Foreground);
assert_eq!(plain.paper, Ink::Background);
```
