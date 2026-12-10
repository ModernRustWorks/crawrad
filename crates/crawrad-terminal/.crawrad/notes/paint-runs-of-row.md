---
id: paint-runs-of-row
kind: doc
target_file: src/paint.rs
line_hint: 212
author: 
created: 
title: "runs_of_row"
tags: []
signature: "pub fn runs_of_row (row : & Row < Cell >) -> Vec < Run >"
---

**One row of the grid as runs**, the trailing blank taken off.

Neighbouring cells drawn the same way become one run. A screen of `cargo`
output is a few dozen runs rather than four thousand cells.

Trailing cells are dropped only while they are **blank**: a space, on the
panel's own background, with nothing under or through it. A run of spaces
on a COLOURED background is not blank — that is how a program draws a bar
— and dropping it would erase it.

# Examples

```rust
use alacritty_terminal::grid::Row;
use alacritty_terminal::term::cell::Cell;

use crawrad_terminal::paint::runs_of_row;

let mut cells = vec![Cell::default(); 4];
for (cell, c) in cells.iter_mut().zip("hi".chars()) {
    cell.c = c;
}
let row = Row::from_vec(cells, 2);
let runs = runs_of_row(&row);
assert_eq!(runs.len(), 1);
assert_eq!(runs[0].text, "hi");
```
