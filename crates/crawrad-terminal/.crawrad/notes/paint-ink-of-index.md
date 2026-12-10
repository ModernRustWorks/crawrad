---
id: paint-ink-of-index
kind: doc
target_file: src/paint.rs
line_hint: 56
author: 
created: 
title: "Ink::of_index"
tags: []
signature: "pub fn of_index (index : u8) -> Ink"
---

The colour of a **256-palette index**.

The first sixteen are the scheme's slots. The rest is not a matter of
taste and never was: 16..=231 is a 6x6x6 cube and 232..=255 a ramp of
greys, both with values fixed by `xterm`. Resolving them here is what
keeps the table out of every drawer that ever paints a cell.

# Examples

```rust
use crawrad_terminal::paint::Ink;

assert_eq!(Ink::of_index(9), Ink::Slot(9));
assert_eq!(Ink::of_index(231), Ink::Rgb { red: 255, green: 255, blue: 255 });
assert_eq!(Ink::of_index(232), Ink::Rgb { red: 8, green: 8, blue: 8 });
```
