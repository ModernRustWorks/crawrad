---
id: pty-grab-of
kind: doc
target_file: src/pty.rs
line_hint: 92
author: 
created: 
title: "of"
tags: []
signature: "pub fn of (clicks : u32 , block : bool) -> Grab"
---

The grab a press asks for, by its clicks and Alt.

Two clicks the word, three the line, Alt a rectangle, else the cells dragged over.

# Examples

```
use crawrad_terminal::pty::Grab;
assert_eq!(Grab::of(1, false), Grab::Cells);
assert_eq!(Grab::of(2, false), Grab::Word);
assert_eq!(Grab::of(3, false), Grab::Lines);
assert_eq!(Grab::of(1, true), Grab::Block);
```
